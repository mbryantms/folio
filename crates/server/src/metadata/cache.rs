//! Response cache for normalized provider payloads.
//!
//! Stores `GenericMetadata` JSON keyed by (provider, entity,
//! external_id) so repeat fetches inside the TTL window avoid burning
//! quota. ComicVine encourages caching; Metron's response shape is
//! stable enough that caching is safe.
//!
//! TTLs are policy (`metadata.cache_ttl_hours.{issues,series,publishers,...}`
//! settings) — defaults: issues=24h, series=168h, publishers/people/etc=720h.
//! TTL is checked at read time; expired rows are treated as misses and
//! overwritten on the next fetch. A nightly cleanup job (M4) sweeps
//! rows older than `max(TTLs) * 2` to bound table growth.

use crate::metadata::identifier::Source;
use crate::metadata::provider::{ConditionalFetch, GenericMetadata};
use chrono::{DateTime, Duration, Utc};
use entity::metadata_cache;
use reqwest::header::{ETAG, HeaderMap, LAST_MODIFIED};
use sea_orm::sea_query::OnConflict;
use sea_orm::{ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter, Set};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::future::Future;
use std::sync::{Arc, Mutex, OnceLock};

/// HTTP validators stored alongside a cached payload (WP-2.9). Sent
/// back as `If-None-Match` / `If-Modified-Since` on the next fetch once
/// the row is past its TTL, so an unchanged upstream resource costs a
/// `304` instead of a full download. Metron's detail endpoints send
/// `Last-Modified`; the `ETag` slot covers endpoints that add one.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Validators {
    pub etag: Option<String>,
    pub last_modified: Option<String>,
}

impl Validators {
    /// Pull the validators off a response. Missing / non-ASCII headers
    /// leave the slot `None`.
    pub fn from_headers(headers: &HeaderMap) -> Self {
        let read = |name| {
            headers
                .get(name)
                .and_then(|v| v.to_str().ok())
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
        };
        Self {
            etag: read(ETAG),
            last_modified: read(LAST_MODIFIED),
        }
    }

    pub fn is_empty(&self) -> bool {
        self.etag.is_none() && self.last_modified.is_none()
    }
}

/// Version of the provider → [`GenericMetadata`] normalization. Stamped
/// onto every cached payload by [`put`]; [`get`] treats a row whose
/// `schema_version` differs as a miss so the next fetch re-pulls live.
///
/// **Bump this whenever a provider mapping starts populating a
/// `GenericMetadata` field it previously left at its default** — serde
/// fills additive fields with defaults on deserialize, so the
/// deserialize-failure guard in [`get`] does *not* catch this class of
/// drift. Bumped to 1 for ComicVine variant covers + first-appearance
/// flags (`associated_images` / `first_appearance_*`). Bumped to 2 for
/// WP-7.8: Metron series details now fill `related_series` (from
/// `associated`, which pre-2 payloads read as always-empty) and take
/// `aliases` from `alt_names` instead of `associated`. Bumped to 3 for the
/// GCD API v2 client: issue details now fill `reprints` and the GCD ids of
/// creators and characters, series details fill `related_series`.
pub const CACHE_SCHEMA_VERSION: i32 = 3;

/// Logical entity types that get cached separately. Keys map 1:1 to
/// the `entity` column on `metadata_cache` and the settings-registry
/// TTL keys.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CacheEntity {
    Series,
    Issue,
    Publisher,
    Person,
    Character,
    Team,
    StoryArc,
    Location,
    Concept,
    Object,
    Imprint,
    Universe,
}

impl CacheEntity {
    pub fn as_str(self) -> &'static str {
        match self {
            CacheEntity::Series => "series",
            CacheEntity::Issue => "issue",
            CacheEntity::Publisher => "publisher",
            CacheEntity::Person => "person",
            CacheEntity::Character => "character",
            CacheEntity::Team => "team",
            CacheEntity::StoryArc => "story_arc",
            CacheEntity::Location => "location",
            CacheEntity::Concept => "concept",
            CacheEntity::Object => "object",
            CacheEntity::Imprint => "imprint",
            CacheEntity::Universe => "universe",
        }
    }

    /// Default TTL used when no `metadata.cache_ttl_hours.<key>`
    /// setting has been written. Matches the values documented in the
    /// metadata-providers-1.0 plan.
    pub fn default_ttl(self) -> Duration {
        match self {
            CacheEntity::Issue => Duration::hours(24),
            CacheEntity::Series => Duration::hours(168),
            _ => Duration::hours(720),
        }
    }
}

/// Read a cached payload — returns `None` if missing OR stale.
pub async fn get<C: ConnectionTrait>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
    ttl: Duration,
) -> Result<Option<GenericMetadata>, sea_orm::DbErr> {
    let Some(row) = metadata_cache::Entity::find_by_id((
        provider.as_str().to_string(),
        entity.as_str().to_string(),
        external_id.to_string(),
    ))
    .one(db)
    .await?
    else {
        return Ok(None);
    };

    // A payload written under an older mapping schema is stale even
    // inside its TTL — additive fields would deserialize to their
    // defaults and silently mask data the current mapping populates.
    if row.schema_version != CACHE_SCHEMA_VERSION {
        return Ok(None);
    }

    let fetched: DateTime<Utc> = row.fetched_at.with_timezone(&Utc);
    if Utc::now() - fetched > ttl {
        return Ok(None);
    }

    Ok(decode_payload(provider, entity, external_id, row.payload))
}

fn decode_payload(
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
    payload: serde_json::Value,
) -> Option<GenericMetadata> {
    match serde_json::from_value::<GenericMetadata>(payload) {
        Ok(m) => Some(m),
        Err(e) => {
            // Schema drift — log and treat as miss so the next fetch
            // overwrites with the current shape.
            tracing::warn!(
                provider = provider.as_str(),
                entity = entity.as_str(),
                external_id,
                error = %e,
                "metadata_cache payload failed to deserialize; treating as miss"
            );
            None
        }
    }
}

/// A cached payload *regardless of TTL*, with the validators the
/// upstream attached. Feeds the conditional-request path: an expired
/// row is still a perfectly good body if the upstream says `304`.
/// Schema-version mismatches and undecodable payloads are still misses
/// — a 304 can't fix a payload written under an older mapping.
pub async fn get_stale<C: ConnectionTrait>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
) -> Result<Option<(GenericMetadata, Validators)>, sea_orm::DbErr> {
    let Some(row) = metadata_cache::Entity::find_by_id((
        provider.as_str().to_string(),
        entity.as_str().to_string(),
        external_id.to_string(),
    ))
    .one(db)
    .await?
    else {
        return Ok(None);
    };
    if row.schema_version != CACHE_SCHEMA_VERSION {
        return Ok(None);
    }
    let validators = Validators {
        etag: row.etag,
        last_modified: row.last_modified,
    };
    Ok(decode_payload(provider, entity, external_id, row.payload).map(|m| (m, validators)))
}

/// Refresh `fetched_at` on an existing row after a `304` so the TTL
/// window restarts without rewriting the payload.
pub async fn touch<C: ConnectionTrait>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
) -> Result<(), sea_orm::DbErr> {
    metadata_cache::Entity::update_many()
        .col_expr(
            metadata_cache::Column::FetchedAt,
            sea_orm::sea_query::Expr::value(Utc::now()),
        )
        .filter(metadata_cache::Column::Provider.eq(provider.as_str()))
        .filter(metadata_cache::Column::Entity.eq(entity.as_str()))
        .filter(metadata_cache::Column::ExternalId.eq(external_id))
        .exec(db)
        .await?;
    Ok(())
}

/// Lenient lookup of a cached series' display name + start year, for UI
/// labelling (the provider-coverage + alternate-series cards). Ignores
/// TTL + schema version on purpose — a slightly stale series *name* is
/// far better than showing a bare id, and this never feeds matching or
/// apply logic. Returns `None` when the series isn't cached at all.
pub async fn series_display_meta<C: ConnectionTrait>(
    db: &C,
    provider: Source,
    external_id: &str,
) -> Option<(Option<String>, Option<i32>)> {
    let row = metadata_cache::Entity::find_by_id((
        provider.as_str().to_string(),
        CacheEntity::Series.as_str().to_string(),
        external_id.to_string(),
    ))
    .one(db)
    .await
    .ok()
    .flatten()?;
    let name = row
        .payload
        .get("series_name")
        .and_then(|v| v.as_str())
        .filter(|s| !s.trim().is_empty())
        .map(str::to_owned);
    let year = row.payload.get("year_began").and_then(|v| {
        v.as_i64()
            .or_else(|| v.as_str().and_then(|s| s.parse::<i64>().ok()))
            .map(|n| n as i32)
    });
    Some((name, year))
}

/// Upsert a freshly-fetched payload with no validators (clears any the
/// row carried — the payload came from an unconditional fetch).
pub async fn put<C: ConnectionTrait>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
    payload: &GenericMetadata,
) -> Result<(), sea_orm::DbErr> {
    put_with_validators(
        db,
        provider,
        entity,
        external_id,
        payload,
        &Validators::default(),
    )
    .await
}

/// Upsert a freshly-fetched payload together with the `ETag` /
/// `Last-Modified` the upstream attached.
pub async fn put_with_validators<C: ConnectionTrait>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
    payload: &GenericMetadata,
    validators: &Validators,
) -> Result<(), sea_orm::DbErr> {
    let json = serde_json::to_value(payload)
        .map_err(|e| sea_orm::DbErr::Custom(format!("serialize GenericMetadata: {e}")))?;
    let am = metadata_cache::ActiveModel {
        provider: Set(provider.as_str().to_string()),
        entity: Set(entity.as_str().to_string()),
        external_id: Set(external_id.to_string()),
        payload: Set(json),
        fetched_at: Set(Utc::now().into()),
        schema_version: Set(CACHE_SCHEMA_VERSION),
        etag: Set(validators.etag.clone()),
        last_modified: Set(validators.last_modified.clone()),
    };
    metadata_cache::Entity::insert(am)
        .on_conflict(
            OnConflict::columns([
                metadata_cache::Column::Provider,
                metadata_cache::Column::Entity,
                metadata_cache::Column::ExternalId,
            ])
            .update_columns([
                metadata_cache::Column::Payload,
                metadata_cache::Column::FetchedAt,
                metadata_cache::Column::SchemaVersion,
                metadata_cache::Column::Etag,
                metadata_cache::Column::LastModified,
            ])
            .to_owned(),
        )
        .exec(db)
        .await?;
    Ok(())
}

/// Per-key async locks coordinating [`get_or_fetch`] single-flight, keyed by
/// `"{provider}:{entity}:{external_id}"`. Entries are never removed — one cheap
/// `Arc<tokio::Mutex<()>>` per distinct key ever fetched (bounded by library
/// size), so the resident footprint is negligible for a self-hosted instance.
fn keyed_locks() -> &'static Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>> {
    static LOCKS: OnceLock<Mutex<HashMap<String, Arc<tokio::sync::Mutex<()>>>>> = OnceLock::new();
    LOCKS.get_or_init(|| Mutex::new(HashMap::new()))
}

/// PERF-4: single-flight `get` → `fetch` → `put`. On a cache miss, only the
/// first concurrent caller for a given `(provider, entity, external_id)` runs
/// `fetch`; the rest block on a per-key async lock and then re-read the cache
/// (which the leader has populated), so identical concurrent fetches don't
/// stampede the provider or burn its rate-limit quota. On a fetch error the
/// waiters just fetch themselves (no negative caching) — same observable
/// behaviour as the pre-existing get→fetch→put, minus the stampede.
pub async fn get_or_fetch<C, F, Fut, E>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
    ttl: Duration,
    fetch: F,
) -> Result<GenericMetadata, E>
where
    C: ConnectionTrait,
    F: FnOnce() -> Fut,
    Fut: Future<Output = Result<GenericMetadata, E>>,
{
    if let Ok(Some(hit)) = get(db, provider, entity, external_id, ttl).await {
        return Ok(hit);
    }
    let key = format!("{}:{}:{}", provider.as_str(), entity.as_str(), external_id);
    let lock = {
        let mut map = keyed_locks().lock().unwrap();
        map.entry(key)
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(())))
            .clone()
    };
    let _guard = lock.lock().await;
    // Re-check under the lock: a concurrent leader may have just populated it.
    if let Ok(Some(hit)) = get(db, provider, entity, external_id, ttl).await {
        return Ok(hit);
    }
    let fresh = fetch().await?;
    let _ = put(db, provider, entity, external_id, &fresh).await;
    Ok(fresh)
}

/// Conditional-request twin of [`get_or_fetch`] (WP-2.9). Same
/// single-flight shape, but on a miss the stale row (if any) supplies
/// its validators to `fetch`; a [`ConditionalFetch::NotModified`]
/// answer refreshes the row's `fetched_at` and returns the stale body,
/// so an unchanged upstream resource costs one `304` instead of a
/// download. A fresh body is stored with the validators it carried.
///
/// `fetch` is `Fn` (not `FnOnce`) because a `304` with no usable stale
/// row — a provider bug, or a row purged between the two reads — has to
/// be re-fetched unconditionally.
pub async fn get_or_revalidate<C, F, Fut, E>(
    db: &C,
    provider: Source,
    entity: CacheEntity,
    external_id: &str,
    ttl: Duration,
    fetch: F,
) -> Result<GenericMetadata, E>
where
    C: ConnectionTrait,
    F: Fn(Option<Validators>) -> Fut,
    Fut: Future<Output = Result<ConditionalFetch, E>>,
{
    if let Ok(Some(hit)) = get(db, provider, entity, external_id, ttl).await {
        return Ok(hit);
    }
    let key = format!("{}:{}:{}", provider.as_str(), entity.as_str(), external_id);
    let lock = {
        let mut map = keyed_locks().lock().unwrap();
        map.entry(key)
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(())))
            .clone()
    };
    let _guard = lock.lock().await;
    if let Ok(Some(hit)) = get(db, provider, entity, external_id, ttl).await {
        return Ok(hit);
    }
    let stale = get_stale(db, provider, entity, external_id)
        .await
        .ok()
        .flatten();
    let validators = stale
        .as_ref()
        .map(|(_, v)| v.clone())
        .filter(|v| !v.is_empty());
    let mut outcome = fetch(validators.clone()).await?;
    if matches!(outcome, ConditionalFetch::NotModified) && stale.is_none() {
        // A 304 with nothing to serve — only reachable if the row was
        // purged between the two reads. Go unconditional once.
        tracing::warn!(
            provider = provider.as_str(),
            entity = entity.as_str(),
            external_id,
            "metadata_cache: 304 with no cached body; refetching unconditionally"
        );
        outcome = fetch(None).await?;
    }
    match outcome {
        ConditionalFetch::Fresh {
            payload,
            validators,
        } => {
            let _ =
                put_with_validators(db, provider, entity, external_id, &payload, &validators).await;
            Ok(*payload)
        }
        ConditionalFetch::NotModified => {
            let _ = touch(db, provider, entity, external_id).await;
            tracing::debug!(
                provider = provider.as_str(),
                entity = entity.as_str(),
                external_id,
                "metadata_cache revalidated via 304"
            );
            // Stale body is present here: the `is_none()` guard above
            // re-fetched otherwise, and a provider only answers 304 to
            // a validator-carrying request. Empty metadata is the
            // defensive floor for a misbehaving upstream, not a path a
            // conforming provider can reach.
            Ok(stale.map(|(payload, _)| payload).unwrap_or_default())
        }
    }
}

/// Delete every cached payload for a provider — used when the operator
/// rotates the API key, so the next fetch goes live.
pub async fn purge_provider<C: ConnectionTrait>(
    db: &C,
    provider: Source,
) -> Result<u64, sea_orm::DbErr> {
    let res = metadata_cache::Entity::delete_many()
        .filter(metadata_cache::Column::Provider.eq(provider.as_str()))
        .exec(db)
        .await?;
    Ok(res.rows_affected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_ttls_match_plan() {
        assert_eq!(CacheEntity::Issue.default_ttl(), Duration::hours(24));
        assert_eq!(CacheEntity::Series.default_ttl(), Duration::hours(168));
        assert_eq!(CacheEntity::Publisher.default_ttl(), Duration::hours(720));
        assert_eq!(CacheEntity::Character.default_ttl(), Duration::hours(720));
    }

    #[test]
    fn cache_entity_strings_are_snake_case() {
        assert_eq!(CacheEntity::StoryArc.as_str(), "story_arc");
        assert_eq!(CacheEntity::Person.as_str(), "person");
    }
}
