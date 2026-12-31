//! Grand Comics Database client (`www.comics.org/api/v2/`).
//!
//! The third [`MetadataProvider`], behind ComicVine and Metron in
//! priority. GCD's value is coverage the other two lack: Golden/Silver
//! Age runs, non-US editions, and per-story credits.
//!
//! ## API shape (verified against GCD's source and live responses,
//! 2026-12-30)
//!
//! - `GET /series/?search=…&year_began=…` — series search, exact titles
//!   ranked first.
//! - `GET /issues/?series=…&number=…` — one number of a series: the base
//!   issue and every variant, covers included. `?variant_of=false` lists
//!   the base issues, `?barcode=` finds one by its barcode.
//! - `GET /series/{id}/`, `/issues/{id}/`, `/stories/{id}/` — details. Only
//!   the story record names creators, characters and reprints by id.
//! - `GET /series-bonds/`, `/reprints/`, `/creators/{id}/`,
//!   `/characters/{id}/`, `/groups/{id}/`.
//! - v1 (`/api/…`) still has two things v2 lacks: the name + number lookup
//!   across series, and the notes on editors and characters. It is only
//!   ever an optional extra, so v1 going away costs detail, not matches.
//!
//! `docs/dev/metadata-providers.md` § GCD has the field audit and the
//! request cost of each operation.
//!
//! ## Request economy
//!
//! Searches, number lookups and listing pages are cached in Redis for a
//! day, series summaries for a week. The number lookup a search makes
//! already holds the variants the apply needs. Extras (stories, v1 notes,
//! bonds, covers of series) stop at [`EXTRAS_BUDGET_FLOOR`].
//!
//! ## Tolerance
//!
//! Every payload is parsed as an untyped [`serde_json::Value`] and read
//! through alias lists ([`str_field`] and friends): a missing, renamed (to
//! a known alias) or re-typed field degrades to `None` instead of failing
//! the search. The same readers handle v1 and v2. Only a body that isn't
//! JSON at all is an [`ProviderError::InvalidResponse`]; a list item with
//! no recoverable id is skipped, not fatal.
//!
//! ## Auth + rate
//!
//! GCD allows anonymous clients **30 requests/hour** and authenticated
//! (HTTP Basic, a free comics.org account) clients **2,000/day**. Folio
//! requires the account and paces itself with two local buckets —
//! 200/hour ([`rate_limit::GCD_HOUR`]) and 2,000/day
//! ([`rate_limit::GCD_DAY`]) — plus a 1 req/s velocity floor. GCD sends no
//! budget headers; the admin budget bar is derived from the local day
//! bucket. A 429 carries `Retry-After`, which [`http::retry_after_secs`]
//! honours.
//!
//! ## Covers
//!
//! `cover_url` carries a short-lived `?verify=` signature. It is fetched as
//! received and remembered without it
//! ([`crate::metadata::cover_block::stable_url`]). The image host has at
//! times answered every server with a Cloudflare challenge; Folio never
//! tries to pass one, and `cover_block` remembers the refusal for an hour.
//!
//! ## License
//!
//! GCD data is CC BY-SA 4.0; the canonical comics.org links Folio
//! stores in `external_ids` drive the attribution footer
//! (`<SourcesFooter>`).

use crate::config::Config;
use crate::metadata::budget;
use crate::metadata::cache::Validators;
use crate::metadata::cover_block::stable_url;
use crate::metadata::http;
use crate::metadata::identifier::{Identifier, Source, canonical_url};
use crate::metadata::matcher::canonical_issue_number;
use crate::metadata::provider::{
    ConditionalFetch, CreditCandidate, EntityCandidate, GenericMetadata, IssueCandidate,
    IssueListOpts, IssueQuery, MetadataProvider, ProviderError, ProviderIssue, ProviderResult,
    ProviderSeriesIssues, ProviderSeriesRef, QuotaSnapshot, ReprintCandidate, SeriesCandidate,
    SeriesQuery, VariantCoverCandidate,
};
use crate::metadata::rate_limit::{self, BucketDef, Reservation};
use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use chrono::{NaiveDate, Utc};
use entity::series_relationship::RelationshipKind;
use redis::AsyncCommands;
use redis::aio::ConnectionManager;
use reqwest::header::{ACCEPT, AUTHORIZATION, IF_MODIFIED_SINCE, IF_NONE_MATCH};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, LazyLock};
use std::time::{Duration, Instant};
use tokio::sync::Mutex;

const USER_AGENT: &str = crate::build_info::USER_AGENT_METADATA;

const DEFAULT_BASE_URL: &str = "https://www.comics.org";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Wall-clock budget for one logical API call including retries (same
/// figure as the Metron client).
const REQUEST_DEADLINE: Duration = Duration::from_secs(75);

/// GCD asks API clients to stay at or under one request per second.
const VELOCITY_FLOOR: Duration = Duration::from_millis(1100);

/// How long a series summary / publisher name stays in Redis. Both are
/// near-immutable on GCD and every issue fetch needs them, so caching
/// is what keeps an issue apply at one request instead of three.
pub const SUMMARY_TTL_SECS: u64 = 7 * 24 * 3600;

/// How long search results, number lookups and series listings stay in
/// Redis. Shorter than the summary: indexers add issues and variants daily.
pub const INDEX_TTL_SECS: u64 = 24 * 3600;

/// A detail is fetched whole again after this long even while GCD answers
/// `304`: its `ETag` doesn't change when only a story or a bond does.
const FULL_REFETCH_SECS: u64 = 30 * 24 * 3600;

/// How long v1 is left alone after it 404s a record v2 has.
const V1_RETIRED_SECS: u64 = 24 * 3600;

/// Largest page API v2 serves.
pub const MAX_PAGE_SIZE: usize = 200;

/// Requests one series search costs at most (see [`search_terms`]).
pub const SEARCH_REQUEST_CAP: u32 = 3;

/// Pages read per series listing (5,000 issues); a runaway guard.
const LIST_PAGE_CAP: u32 = 25;

/// Series asked for the number in a broad issue search.
const BROAD_SERIES_CAP: usize = 3;

/// Stored spellings of one number tried in a narrowed search.
const STORED_NUMBER_CAP: usize = 2;

/// Barcodes looked up per broad issue search.
const BARCODE_CAP: usize = 2;

/// Series candidates given a cover per search.
const SERIES_COVER_CAP: usize = 3;

/// Comic stories whose full record is read per issue, longest first.
const STORY_DETAIL_CAP: usize = 3;

/// Optional requests (variants, story records, v1 annotations, reprints,
/// bonds, series covers) only run while this many remain in both buckets,
/// so a bulk apply spends the budget on searches and issue details first.
pub const EXTRAS_BUDGET_FLOOR: u32 = 40;

type Pacer = Arc<Mutex<Option<Instant>>>;

/// The request pacer of an API host. Jobs build their own client, so the
/// one-request-per-second floor has to be shared to hold.
fn pacer_for(base_url: &str) -> Pacer {
    static PACERS: LazyLock<std::sync::Mutex<HashMap<String, Pacer>>> =
        LazyLock::new(Default::default);
    let mut map = PACERS.lock().unwrap_or_else(|e| e.into_inner());
    map.entry(base_url.to_owned()).or_default().clone()
}

/// HTTP Basic credentials for a comics.org account.
#[derive(Clone, Debug)]
pub struct GcdCredentials {
    pub username: String,
    pub password: String,
}

impl GcdCredentials {
    /// Username + password when both are set (trimmed — a pasted value
    /// commonly drags a trailing newline), else `None` (unconfigured).
    pub fn from_config(cfg: &Config) -> Option<Self> {
        let username = cfg
            .gcd_username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        let password = cfg
            .gcd_password
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        Some(Self {
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }

    fn header_value(&self) -> String {
        let creds = B64.encode(format!("{}:{}", self.username.trim(), self.password.trim()));
        format!("Basic {creds}")
    }
}

#[derive(Clone)]
pub struct GcdClient {
    inner: Arc<Inner>,
}

struct Inner {
    auth_header: String,
    base_url: String,
    http: reqwest::Client,
    redis: ConnectionManager,
    hour_bucket: BucketDef,
    day_bucket: BucketDef,
    /// Start of the last request sent or scheduled — enforces
    /// [`VELOCITY_FLOOR`] across every client in the process.
    last_request: Pacer,
    /// Network requests sent by this client instance (provider coverage
    /// reports what a listing actually cost).
    sent: std::sync::atomic::AtomicU32,
}

/// The slice of a GCD series every issue mapping needs, cached in Redis
/// under `metadata:gcd:series:<id>`.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct SeriesSummary {
    pub name: Option<String>,
    pub year_began: Option<i32>,
    pub publisher: Option<String>,
    pub publishing_format: Option<String>,
    pub binding: Option<String>,
    pub language: Option<String>,
}

impl GcdClient {
    pub fn new(username: &str, password: &str, redis: ConnectionManager) -> Self {
        Self::with_base_url(username, password, DEFAULT_BASE_URL.to_owned(), redis)
    }

    pub fn with_base_url(
        username: &str,
        password: &str,
        base_url: String,
        redis: ConnectionManager,
    ) -> Self {
        Self::with_credentials(
            GcdCredentials {
                username: username.to_owned(),
                password: password.to_owned(),
            },
            base_url,
            redis,
        )
    }

    /// Build from the runtime config. `None` when the credential pair is
    /// incomplete. Doesn't consult `gcd_enabled` — that gate belongs to
    /// the caller so the admin "Test" button can exercise a
    /// disabled-but-configured provider.
    pub fn from_config(cfg: &Config, redis: ConnectionManager) -> Option<Self> {
        let creds = GcdCredentials::from_config(cfg)?;
        let base_url = cfg
            .gcd_base_url
            .clone()
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        Some(Self::with_credentials(creds, base_url, redis))
    }

    pub fn with_credentials(
        creds: GcdCredentials,
        base_url: String,
        redis: ConnectionManager,
    ) -> Self {
        Self {
            inner: Arc::new(Inner {
                auth_header: creds.header_value(),
                base_url: base_url.trim_end_matches('/').to_owned(),
                http: http::build_client(USER_AGENT, DEFAULT_TIMEOUT),
                redis,
                hour_bucket: rate_limit::GCD_HOUR,
                day_bucket: rate_limit::GCD_DAY,
                last_request: pacer_for(base_url.trim_end_matches('/')),
                sent: std::sync::atomic::AtomicU32::new(0),
            }),
        }
    }

    /// Reserve both buckets, then sleep out the velocity floor.
    async fn reserve_slot(&self) -> ProviderResult<()> {
        let mut redis = self.inner.redis.clone();
        for bucket in [&self.inner.hour_bucket, &self.inner.day_bucket] {
            match rate_limit::reserve(&mut redis, bucket).await {
                Ok(Reservation::Granted { .. }) => {}
                Ok(Reservation::Denied { retry_after_secs }) => {
                    return Err(ProviderError::QuotaExceeded { retry_after_secs });
                }
                Err(e) => return Err(ProviderError::Transport(format!("redis: {e}"))),
            }
        }
        // Take the next free second, then wait for it outside the lock.
        let start = {
            let mut last = self.inner.last_request.lock().await;
            let now = Instant::now();
            let start = last.map_or(now, |prev| now.max(prev + VELOCITY_FLOOR));
            *last = Some(start);
            start
        };
        tokio::time::sleep_until(start.into()).await;
        Ok(())
    }

    /// Build `<base>/api/[v2/]<segments…>/` with each segment
    /// percent-encoded as a single path segment (v1 puts series names in
    /// the path; GCD's Apache front end 404s an encoded slash there, so v1
    /// callers pass names through [`search_name`]).
    fn api_url(&self, version: ApiVersion, segments: &[&str]) -> ProviderResult<url::Url> {
        let mut url = url::Url::parse(&self.inner.base_url)
            .map_err(|e| ProviderError::Transport(format!("bad GCD base URL: {e}")))?;
        {
            let mut path = url
                .path_segments_mut()
                .map_err(|_| ProviderError::Transport("GCD base URL cannot be a base".into()))?;
            path.pop_if_empty().push("api");
            if version == ApiVersion::V2 {
                path.push("v2");
            }
            for s in segments {
                path.push(s);
            }
            // Trailing slash — Django's router requires it.
            path.push("");
        }
        Ok(url)
    }

    /// One authenticated GET: bucket reservation → retrying send → status
    /// classification. Returns the response for `2xx`, and for `304` when
    /// `validators` were sent. The last error / clear is recorded in Redis
    /// for the admin card, for v2 only: v1 requests are optional extras
    /// whose failure is not a provider fault.
    async fn send(
        &self,
        version: ApiVersion,
        segments: &[&str],
        query: &[(&str, String)],
        validators: Option<&Validators>,
    ) -> ProviderResult<http::Response> {
        self.reserve_slot().await?;
        self.inner
            .sent
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let url = self.api_url(version, segments)?;
        let opts = http::RequestOpts {
            deadline: Some(Instant::now() + REQUEST_DEADLINE),
            ..Default::default()
        };
        let build = || {
            let mut req = self
                .inner
                .http
                .get(url.clone())
                .header(AUTHORIZATION, &self.inner.auth_header)
                .header(ACCEPT, "application/json");
            if !query.is_empty() {
                req = req.query(query);
            }
            if let Some(v) = validators {
                if let Some(etag) = v.etag.as_deref() {
                    req = req.header(IF_NONE_MATCH, etag);
                }
                if let Some(lm) = v.last_modified.as_deref() {
                    req = req.header(IF_MODIFIED_SINCE, lm);
                }
            }
            req
        };
        let core = version == ApiVersion::V2;
        let resp =
            match http::send_with_retry(build, &opts, &|s| s.to_owned(), || self.reserve_slot())
                .await
            {
                Ok(resp) => resp,
                Err(e) => {
                    if core {
                        budget::record_error(&self.inner.redis, Source::Gcd, &e.to_string()).await;
                    }
                    return Err(e);
                }
            };
        let status = resp.status;
        let not_modified = status == reqwest::StatusCode::NOT_MODIFIED && validators.is_some();
        if status.is_success() || not_modified {
            if core {
                budget::clear_error(&self.inner.redis, Source::Gcd).await;
            }
            return Ok(resp);
        }
        let err = match status.as_u16() {
            401 | 403 => ProviderError::Unauthorized(resp.snippet(256)),
            404 | 410 => ProviderError::NotFound(resp.snippet(256)),
            429 => ProviderError::QuotaExceeded {
                retry_after_secs: http::retry_after_secs(
                    &resp.headers,
                    http::DEFAULT_RETRY_AFTER_SECS,
                ),
            },
            _ => ProviderError::Upstream(format!("HTTP {status}: {}", resp.snippet(256))),
        };
        if core {
            if let ProviderError::QuotaExceeded { retry_after_secs } = err {
                // GCD's throttle answered before our bucket did: drain the
                // window its `Retry-After` points at.
                let bucket = if retry_after_secs <= rate_limit::GCD_HOUR.window.as_secs() {
                    rate_limit::GCD_HOUR
                } else {
                    rate_limit::GCD_DAY
                };
                let mut redis = self.inner.redis.clone();
                rate_limit::exhaust(&mut redis, &bucket, retry_after_secs).await;
            }
            budget::record_error(&self.inner.redis, Source::Gcd, &err.to_string()).await;
        }
        Err(err)
    }

    /// GET an API v2 route.
    async fn v2(&self, segments: &[&str], query: &[(&str, String)]) -> ProviderResult<Value> {
        let resp = self.send(ApiVersion::V2, segments, query, None).await?;
        self.parse_v2(&resp).await
    }

    async fn parse_v2(&self, resp: &http::Response) -> ProviderResult<Value> {
        match serde_json::from_slice::<Value>(&resp.body) {
            Ok(v) => Ok(v),
            Err(e) => {
                let err = ProviderError::InvalidResponse(format!("GCD body is not JSON: {e}"));
                budget::record_error(&self.inner.redis, Source::Gcd, &err.to_string()).await;
                Err(err)
            }
        }
    }

    /// Conditional v2 detail GET. `None` is a `304`. Validators are only
    /// sent while the [`FULL_REFETCH_SECS`] marker for the record lives:
    /// GCD computes a record's `ETag` from that record alone, so an edit to
    /// one of an issue's stories (or a new series bond) would otherwise
    /// never be seen.
    async fn v2_detail(
        &self,
        entity: &str,
        id: &str,
        validators: Option<&Validators>,
    ) -> ProviderResult<Option<(Value, Validators)>> {
        let validators = match validators.filter(|v| !v.is_empty()) {
            Some(v)
                if self
                    .cache_get::<bool>(&full_key(entity, id))
                    .await
                    .is_some() =>
            {
                Some(v)
            }
            _ => None,
        };
        let resp = self
            .send(ApiVersion::V2, &[entity, id], &[], validators)
            .await?;
        if resp.status == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(None);
        }
        let v = self.parse_v2(&resp).await?;
        Ok(Some((v, Validators::from_headers(&resp.headers))))
    }

    /// Close a detail fetch: a complete payload keeps its validators and
    /// starts the full-refetch clock; one that skipped an optional request
    /// carries none, so the next refresh fetches it whole.
    async fn finish_detail(
        &self,
        entity: &str,
        id: &str,
        payload: GenericMetadata,
        validators: Validators,
        complete: bool,
    ) -> ConditionalFetch {
        if complete {
            self.cache_put(&full_key(entity, id), &true, FULL_REFETCH_SECS)
                .await;
        }
        ConditionalFetch::Fresh {
            payload: Box::new(payload),
            validators: if complete {
                validators
            } else {
                Validators::default()
            },
        }
    }

    /// GET an API v1 route. v1 is the older API; Folio asks it only for
    /// what v2 doesn't publish yet, and always as an optional extra. GCD
    /// throttles it separately, so its `429` pauses v1 alone, and a `404`
    /// on a record v2 has (v1 retired) pauses it for a day.
    async fn v1(&self, segments: &[&str]) -> ProviderResult<Value> {
        if self.cache_get::<bool>(V1_PAUSED_KEY).await.is_some() {
            return Err(ProviderError::NotFound("GCD API v1 is paused".into()));
        }
        let query = [("format", "json".to_owned())];
        match self.send(ApiVersion::V1, segments, &query, None).await {
            Ok(resp) => serde_json::from_slice(&resp.body).map_err(|e| {
                ProviderError::InvalidResponse(format!("GCD v1 body is not JSON: {e}"))
            }),
            Err(ProviderError::QuotaExceeded { retry_after_secs }) => {
                // Our own bucket denies before anything is sent; that is a
                // real "out of budget" and must stay one.
                if !self.has_budget(1).await {
                    return Err(ProviderError::QuotaExceeded { retry_after_secs });
                }
                self.cache_put(V1_PAUSED_KEY, &true, retry_after_secs.max(60))
                    .await;
                Err(ProviderError::NotFound("GCD API v1 is throttled".into()))
            }
            Err(e) => Err(e),
        }
    }

    /// Whether at least `floor` requests remain in both buckets. Optional
    /// requests check a floor first so a bulk run spends the budget on
    /// searches and issue details before extras.
    async fn has_budget(&self, floor: u32) -> bool {
        let mut redis = self.inner.redis.clone();
        for bucket in [&self.inner.hour_bucket, &self.inner.day_bucket] {
            match rate_limit::snapshot(&mut redis, bucket).await {
                Ok((remaining, _)) if remaining >= floor => {}
                _ => return false,
            }
        }
        true
    }

    async fn cache_get<T: serde::de::DeserializeOwned>(&self, key: &str) -> Option<T> {
        let mut conn = self.inner.redis.clone();
        let raw: Option<String> = conn.get(key).await.ok().flatten();
        raw.and_then(|s| serde_json::from_str(&s).ok())
    }

    async fn cache_put<T: Serialize>(&self, key: &str, value: &T, ttl_secs: u64) {
        let Ok(raw) = serde_json::to_string(value) else {
            return;
        };
        let mut conn = self.inner.redis.clone();
        let _: Result<(), _> = conn.set_ex(key, raw, ttl_secs).await;
    }

    /// Series summary for `series_id`, Redis-cached. One request on a miss.
    /// Best-effort: a failure leaves the series fields empty.
    async fn series_summary(&self, series_id: &str) -> Option<SeriesSummary> {
        if let Some(s) = self.cached_summary(series_id).await {
            return Some(s);
        }
        let v = self.v2(&["series", series_id], &[]).await.ok()?;
        let summary = summary_from_series(&v);
        self.store_summary(series_id, &summary).await;
        Some(summary)
    }

    async fn cached_summary(&self, series_id: &str) -> Option<SeriesSummary> {
        self.cache_get(&format!("metadata:gcd:series:{series_id}"))
            .await
    }

    async fn store_summary(&self, series_id: &str, summary: &SeriesSummary) {
        self.cache_put(
            &format!("metadata:gcd:series:{series_id}"),
            summary,
            SUMMARY_TTL_SECS,
        )
        .await;
    }

    /// `GET /series/?search=…[&year_began=…]` — GCD ranks exact titles
    /// first, then prefixes, then substrings, so one page is enough even
    /// for "Batman" (99 series of that exact title).
    /// Cached for [`INDEX_TTL_SECS`]: a batch over one series' issues asks
    /// the same question once.
    async fn series_rows(
        &self,
        name: &str,
        year_began: Option<i32>,
    ) -> ProviderResult<Vec<SeriesRow>> {
        let key = format!(
            "metadata:gcd:v2:search:{}:{}",
            name.to_lowercase(),
            year_began.map(|y| y.to_string()).unwrap_or_default()
        );
        if let Some(rows) = self.cache_get::<Vec<SeriesRow>>(&key).await {
            return Ok(rows);
        }
        let mut query = vec![
            ("search", name.to_owned()),
            ("page_size", MAX_PAGE_SIZE.to_string()),
        ];
        if let Some(y) = year_began {
            query.push(("year_began", y.to_string()));
        }
        let body = self.v2(&["series"], &query).await?;
        let rows: Vec<SeriesRow> = result_items(&body)
            .into_iter()
            .filter_map(SeriesRow::from_value)
            .collect();
        self.cache_put(&key, &rows, INDEX_TTL_SECS).await;
        Ok(rows)
    }

    /// Every issue row (base and variants) GCD files under `number` in a
    /// series: one request that carries the covers of all of them. `number`
    /// is matched exactly as GCD stores it. Cached for [`INDEX_TTL_SECS`]
    /// so the apply after a search reuses the search's answer.
    async fn rows_for_number(&self, series_id: &str, number: &str) -> ProviderResult<Vec<Value>> {
        let key = number_rows_key(series_id, number);
        if let Some(rows) = self.cache_get::<Vec<Value>>(&key).await {
            return Ok(rows);
        }
        let query = [
            ("series", series_id.to_owned()),
            ("number", number.to_owned()),
            ("page_size", MAX_PAGE_SIZE.to_string()),
        ];
        let body = self.v2(&["issues"], &query).await?;
        let rows: Vec<Value> = result_items(&body).into_iter().cloned().collect();
        if !rows.is_empty() {
            self.cache_put(&key, &rows, INDEX_TTL_SECS).await;
        }
        Ok(rows)
    }

    /// The series' base issues in GCD's order, and whether the listing is
    /// complete. Pages of [`MAX_PAGE_SIZE`] are cached one by one, so a
    /// walk the quota interrupts resumes where it stopped.
    async fn series_listing(
        &self,
        series_id: &str,
        max_pages: u32,
    ) -> ProviderResult<(Vec<ListedIssue>, bool)> {
        let mut out = Vec::new();
        for page in 1..=max_pages.max(1) {
            let got = match self.cached_listing_page(series_id, page).await {
                Some(p) => p,
                None => {
                    let mut query = vec![
                        ("series", series_id.to_owned()),
                        ("variant_of", "false".to_owned()),
                        ("page_size", MAX_PAGE_SIZE.to_string()),
                    ];
                    if page > 1 {
                        query.push(("page", page.to_string()));
                    }
                    let body = self.v2(&["issues"], &query).await?;
                    let p = ListingPage {
                        issues: result_items(&body)
                            .into_iter()
                            .filter_map(ListedIssue::from_value)
                            .collect(),
                        more: has_next_page(&body),
                    };
                    self.cache_put(&listing_key(series_id, page), &p, INDEX_TTL_SECS)
                        .await;
                    p
                }
            };
            out.extend(got.issues);
            if !got.more {
                return Ok((out, true));
            }
        }
        tracing::debug!(
            series_id,
            max_pages,
            "gcd: issue listing stopped at the page cap"
        );
        Ok((out, false))
    }

    async fn cached_listing_page(&self, series_id: &str, page: u32) -> Option<ListingPage> {
        self.cache_get(&listing_key(series_id, page)).await
    }

    /// The whole listing when every page of it is cached (no request).
    async fn cached_listing(&self, series_id: &str) -> Option<Vec<ListedIssue>> {
        let mut out = Vec::new();
        for page in 1..=LIST_PAGE_CAP {
            let p = self.cached_listing_page(series_id, page).await?;
            out.extend(p.issues);
            if !p.more {
                return Some(out);
            }
        }
        None
    }

    /// [`MetadataProvider::list_series_issues`]: one entry per distinct
    /// number, the entry without a `[label]` winning over a labelled one
    /// (`"500"` over `"500 [Director's Cut]"`).
    async fn list_issues(
        &self,
        series_id: &str,
        opts: &IssueListOpts,
    ) -> ProviderResult<ProviderSeriesIssues> {
        let sent_before = self.inner.sent.load(std::sync::atomic::Ordering::Relaxed);
        let cap = if opts.max_pages == 0 {
            LIST_PAGE_CAP
        } else {
            opts.max_pages
        };
        let (listing, complete) = self.series_listing(series_id, cap).await?;
        let summary = self.series_summary(series_id).await.unwrap_or_default();
        let mut issues: Vec<ProviderIssue> = Vec::new();
        let mut at: HashMap<String, (usize, bool)> = HashMap::new();
        for e in listing {
            let number = canonical_issue_number(&descriptor_number(&e.number));
            if number.is_empty() {
                continue;
            }
            let issue = ProviderIssue {
                external_id: Some(e.id),
                number: number.clone(),
                cover_date: e.cover_date,
                year_only: e.year_only,
            };
            match at.get(&number).copied() {
                None => {
                    at.insert(number, (issues.len(), e.labelled));
                    issues.push(issue);
                }
                Some((pos, true)) if !e.labelled => {
                    issues[pos] = issue;
                    at.insert(number, (pos, false));
                }
                Some(_) => {}
            }
        }
        Ok(ProviderSeriesIssues {
            series_name: summary.name,
            year_began: summary.year_began,
            publisher: summary.publisher,
            issues,
            complete,
            requests: self
                .inner
                .sent
                .load(std::sync::atomic::Ordering::Relaxed)
                .saturating_sub(sent_before),
        })
    }

    /// Narrowed issue search (series already matched): one request for the
    /// number. GCD matches the number as stored, which is not always the
    /// canonical one (`"42 (471)"`, `"[163]"`, `"1/2"`); the series listing
    /// supplies the stored form when it is cached or the plain number finds
    /// nothing.
    async fn search_issue_narrowed(
        &self,
        series_id: &str,
        number: &str,
    ) -> ProviderResult<Vec<IssueCandidate>> {
        let wanted = issue_number_key(number);
        let cached = self.cached_listing(series_id).await;
        let listed = cached.is_some();
        let mut numbers = match &cached {
            Some(l) => stored_numbers(l, &wanted),
            None => vec![number.to_owned()],
        };
        let mut rows = self.rows_for_numbers(series_id, &numbers, &wanted).await?;
        if !listed && !rows.iter().any(|r| variant_parent_id(r).is_none()) {
            let (listing, _) = self.series_listing(series_id, LIST_PAGE_CAP).await?;
            numbers = stored_numbers(&listing, &wanted);
            rows = self.rows_for_numbers(series_id, &numbers, &wanted).await?;
        }
        if rows.is_empty() {
            return Ok(Vec::new());
        }
        let summary = self.series_summary(series_id).await.unwrap_or_default();
        Ok(rows_to_candidates(&rows, series_id, &summary))
    }

    async fn rows_for_numbers(
        &self,
        series_id: &str,
        numbers: &[String],
        wanted: &str,
    ) -> ProviderResult<Vec<Value>> {
        let mut rows = Vec::new();
        for n in numbers.iter().take(STORED_NUMBER_CAP) {
            rows.extend(self.rows_for_number(series_id, n).await?);
        }
        rows.retain(|r| row_number_key(r) == wanted);
        Ok(rows)
    }

    /// Broad issue search (no series match yet): find the series that
    /// could hold the issue by name and publication span, then ask each for
    /// the number — which also brings the covers the matcher compares. When
    /// none has it, v1's name + number route looks across every series
    /// whose name contains the term.
    async fn search_issue_broad(
        &self,
        query: &IssueQuery,
        series_name: &str,
        number: &str,
        limit: usize,
    ) -> ProviderResult<Vec<IssueCandidate>> {
        let q = search_name(series_name);
        if q.is_empty() {
            return Ok(Vec::new());
        }
        let want = name_key(series_name);
        let wanted = issue_number_key(number);
        let by_barcode = self.search_issue_barcode(&query.barcodes, &wanted).await?;
        if !by_barcode.is_empty() {
            return Ok(by_barcode);
        }
        let mut series: Vec<SeriesRow> = Vec::new();
        for term in search_terms(series_name) {
            series = self.series_rows(&term, None).await?;
            series.retain(|r| name_key(&r.name) == want);
            if !series.is_empty() {
                break;
            }
        }
        series.retain(|r| query.cover_year.is_none_or(|y| r.may_hold_year(y)));
        series.sort_by_key(|r| {
            (
                r.year_distance(query.series_year),
                r.language.as_deref() != Some("en"),
                r.format().format.is_some_and(is_collected_label),
                std::cmp::Reverse(r.issue_count.unwrap_or(0)),
            )
        });
        let mut out: Vec<IssueCandidate> = Vec::new();
        for row in series.iter().take(BROAD_SERIES_CAP) {
            match self.rows_for_number(&row.id, number).await {
                Ok(mut rows) => {
                    rows.retain(|r| row_number_key(r) == wanted);
                    out.extend(rows_to_candidates(&rows, &row.id, &row.summary()));
                }
                Err(e @ ProviderError::QuotaExceeded { .. }) => return Err(e),
                Err(e) => {
                    tracing::debug!(series_id = %row.id, error = %e, "gcd: number lookup failed; skipping");
                }
            }
        }
        if out.is_empty() {
            out = self
                .search_issue_v1(&q, &want, number, query.cover_year)
                .await?;
        }
        out.truncate(limit);
        Ok(out)
    }

    /// Exact barcode lookup (`/issues/?barcode=`), for an issue whose series
    /// isn't matched yet. A variant's barcode leads to its base issue, the
    /// record Folio links. A hit under another number is a mis-tagged file
    /// and is ignored; what is left is scored like any other candidate.
    async fn search_issue_barcode(
        &self,
        barcodes: &[String],
        wanted: &str,
    ) -> ProviderResult<Vec<IssueCandidate>> {
        for code in barcodes.iter().take(BARCODE_CAP) {
            let query = [("barcode", code.clone())];
            let body = self.v2(&["issues"], &query).await?;
            let mut out: Vec<IssueCandidate> = Vec::new();
            for hit in result_items(&body) {
                let (Some(sid), Some(number)) = (
                    related_id(hit, &["series"], "series"),
                    str_field(hit, &["number"]),
                ) else {
                    continue;
                };
                if row_number_key(hit) != wanted {
                    continue;
                }
                let Some(base) = variant_parent_id(hit).or_else(|| entity_id(hit, "issue")) else {
                    continue;
                };
                let rows = self.rows_for_number(&sid, &number).await?;
                let summary = self.series_summary(&sid).await.unwrap_or_default();
                out.extend(
                    rows_to_candidates(&rows, &sid, &summary)
                        .into_iter()
                        .filter(|c| c.external_id == base),
                );
            }
            if !out.is_empty() {
                return Ok(out);
            }
        }
        Ok(Vec::new())
    }

    /// v1's `series/name/{name}/issue/{number}/[year/{year}/]` lookup, the
    /// one cross-series number search GCD offers. Its rows carry no cover,
    /// so the best few are re-read from v2.
    async fn search_issue_v1(
        &self,
        q: &str,
        want: &str,
        number: &str,
        cover_year: Option<i32>,
    ) -> ProviderResult<Vec<IssueCandidate>> {
        let year = cover_year.map(|y| y.to_string());
        // The year is GCD's key date, often a month off the local value
        // around New Year; widen rather than report nothing.
        let mut routes: Vec<Vec<&str>> = Vec::new();
        if let Some(y) = year.as_deref() {
            routes.push(vec!["series", "name", q, "issue", number, "year", y]);
        }
        routes.push(vec!["series", "name", q, "issue", number]);
        let mut found: Vec<(bool, IssueCandidate)> = Vec::new();
        for route in routes {
            let body = match self.v1(&route).await {
                Ok(b) => b,
                Err(e @ ProviderError::QuotaExceeded { .. }) => return Err(e),
                Err(e) => {
                    tracing::debug!(error = %e, "gcd: v1 issue lookup unavailable");
                    break;
                }
            };
            for item in result_items(&body) {
                if variant_parent_id(item).is_some() {
                    continue;
                }
                let Some(c) = issue_list_to_candidate(item) else {
                    continue;
                };
                if found.iter().any(|(_, x)| x.external_id == c.external_id) {
                    continue;
                }
                let exact = c.series_name.as_deref().map(name_key).as_deref() == Some(want);
                found.push((exact, c));
            }
            if !found.is_empty() {
                break;
            }
        }
        // Exact series names first (v1 sorts by name, so "All-Star Batman"
        // precedes "Batman"); stable otherwise.
        found.sort_by_key(|(exact, _)| !*exact);
        let mut out: Vec<IssueCandidate> = found.into_iter().map(|(_, c)| c).collect();
        for c in out.iter_mut().take(BROAD_SERIES_CAP) {
            let Some(sid) = c.series_external_id.clone() else {
                continue;
            };
            match self.rows_for_number(&sid, number).await {
                Ok(rows) => {
                    let summary = self.series_summary(&sid).await.unwrap_or_default();
                    if let Some(full) = rows_to_candidates(&rows, &sid, &summary)
                        .into_iter()
                        .find(|x| x.external_id == c.external_id)
                    {
                        *c = full;
                    }
                }
                // Coverless candidates still match on text.
                Err(ProviderError::QuotaExceeded { .. }) => break,
                Err(e) => {
                    tracing::debug!(series_id = %sid, error = %e, "gcd: cover lookup failed");
                }
            }
        }
        Ok(out)
    }

    /// Cover of a series' first issue, for the compare screen and the cover
    /// match (GCD has no cover on the series itself). Cached; `None` when
    /// the series has none or the budget is low.
    async fn series_cover(&self, series_id: &str) -> Option<String> {
        let key = format!("metadata:gcd:v2:series_cover:{series_id}");
        if let Some(url) = self.cache_get::<String>(&key).await {
            return non_empty(&url);
        }
        if !self.has_budget(EXTRAS_BUDGET_FLOOR).await {
            return None;
        }
        let query = [
            ("series", series_id.to_owned()),
            ("variant_of", "false".to_owned()),
            ("page_size", "1".to_owned()),
        ];
        let body = self.v2(&["issues"], &query).await.ok()?;
        let url = result_items(&body).first().and_then(|r| cover_url(r));
        self.cache_put(&key, &url.clone().unwrap_or_default(), INDEX_TTL_SECS)
            .await;
        url
    }

    /// Everything GCD publishes about an issue. The detail is one request;
    /// the series summary, variants, story records, v1 annotations and
    /// reprints are extras. The flag is `false` when an extra was skipped
    /// or failed (see [`Self::finish_detail`]).
    async fn issue_metadata(&self, v: &Value, requested_id: &str) -> (GenericMetadata, bool) {
        let mut m = issue_detail_metadata(v, requested_id);
        let mut complete = true;
        let id = m
            .source_external_id
            .clone()
            .unwrap_or_else(|| requested_id.to_owned());
        if let Some(series_id) = m.series_external_id.clone() {
            match self.series_summary(&series_id).await {
                Some(summary) => apply_series_summary(&mut m, v, &summary),
                None => complete = false,
            }
            if variant_parent_id(v).is_none() {
                match self.variants_of(&series_id, &id, v).await {
                    Some(variants) => m.variants = variants,
                    None => complete = false,
                }
            }
        }
        if !self.has_budget(EXTRAS_BUDGET_FLOOR).await {
            tracing::debug!(issue_id = %id, "gcd: budget low; skipping issue extras");
            return (m, false);
        }
        let all = stories(v);
        let mut comic: Vec<&Value> = all.iter().copied().filter(|s| is_comic_story(s)).collect();
        if !comic.is_empty() || !m.credits.is_empty() {
            match self.v1(&["issue", &id]).await {
                Ok(old) => fold_v1_annotations(&mut m, &old),
                Err(ProviderError::NotFound(msg)) => {
                    // v2 just returned this record, so v1 not having it
                    // means v1 is going away. Not worth a refetch.
                    tracing::debug!(issue_id = %id, msg, "gcd: v1 has no annotations");
                    self.cache_put(V1_PAUSED_KEY, &true, V1_RETIRED_SECS).await;
                }
                Err(_) => complete = false,
            }
        }
        let collected = m.format.as_deref().is_some_and(is_collected_label);
        comic.sort_by_key(|s| std::cmp::Reverse(story_pages(s)));
        let cap = if collected { 1 } else { STORY_DETAIL_CAP };
        for story in comic.into_iter().take(cap) {
            let Some(story_id) = entity_id(story, "story") else {
                continue;
            };
            match self.v2(&["stories", &story_id], &[]).await {
                Ok(s) => fold_story_detail(&mut m, &s),
                Err(e) => {
                    complete = false;
                    if matches!(e, ProviderError::QuotaExceeded { .. }) {
                        break;
                    }
                }
            }
        }
        // A collection's contents are spread over all of its stories; ask
        // for them in one request.
        if collected {
            let query = [
                ("target_issue", id.clone()),
                ("page_size", MAX_PAGE_SIZE.to_string()),
            ];
            match self.v2(&["reprints"], &query).await {
                Ok(body) => {
                    for r in result_items(&body) {
                        push_reprint(&mut m, r);
                    }
                }
                Err(_) => complete = false,
            }
        }
        (m, complete)
    }

    /// Variant covers of a base issue: GCD models each variant as its own
    /// issue (`variant_of` → base) under the same number, so the number
    /// lookup already lists them all. `None` when they couldn't be read.
    async fn variants_of(
        &self,
        series_id: &str,
        base_id: &str,
        base: &Value,
    ) -> Option<Vec<VariantCoverCandidate>> {
        let number = str_field(base, &["number"])?;
        let cached = self
            .cache_get::<Vec<Value>>(&number_rows_key(series_id, &number))
            .await;
        let rows = match cached {
            Some(rows) => rows,
            None if self.has_budget(EXTRAS_BUDGET_FLOOR).await => {
                self.rows_for_number(series_id, &number).await.ok()?
            }
            None => return None,
        };
        Some(
            rows.iter()
                .filter(|r| variant_parent_id(r).as_deref() == Some(base_id))
                .filter_map(|r| Some(variant_candidate(r, &entity_id(r, "issue")?)))
                .collect(),
        )
    }

    /// Series GCD records as continuing this one's numbering, or continued
    /// by it (`/series-bonds/`). `None` when they couldn't be read.
    async fn series_bonds(&self, series_id: &str) -> Option<Vec<ProviderSeriesRef>> {
        if !self.has_budget(EXTRAS_BUDGET_FLOOR).await {
            return None;
        }
        let mut out: Vec<ProviderSeriesRef> = Vec::new();
        for (side, other, kind) in [
            ("origin", "target", RelationshipKind::ContinuedBy),
            ("target", "origin", RelationshipKind::Continues),
        ] {
            let query = [
                (side, series_id.to_owned()),
                ("page_size", MAX_PAGE_SIZE.to_string()),
            ];
            let body = self.v2(&["series-bonds"], &query).await.ok()?;
            for bond in result_items(&body) {
                if let Some(r) = bond_to_ref(bond, other, kind)
                    && r.id != series_id
                    && !out.iter().any(|x| x.id == r.id)
                {
                    out.push(r);
                }
            }
        }
        Some(out)
    }
}

/// GCD's two API generations. They are throttled separately upstream; both
/// count against Folio's own buckets.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ApiVersion {
    V1,
    V2,
}

/// Redis flag: leave v1 alone until it expires.
const V1_PAUSED_KEY: &str = "metadata:gcd:v1_paused";

fn full_key(entity: &str, id: &str) -> String {
    format!("metadata:gcd:v2:full:{entity}:{id}")
}

fn number_rows_key(series_id: &str, number: &str) -> String {
    format!("metadata:gcd:v2:number:{series_id}:{number}")
}

fn listing_key(series_id: &str, page: u32) -> String {
    format!("metadata:gcd:v2:listing:{series_id}:{page}")
}

/// One base issue of a series, as listed.
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
struct ListedIssue {
    id: String,
    /// The number exactly as GCD stores it (`"42 (471)"`), which is what
    /// the `number` filter matches.
    number: String,
    /// The descriptor carries a `[label]`.
    labelled: bool,
    cover_date: Option<NaiveDate>,
    year_only: bool,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct ListingPage {
    issues: Vec<ListedIssue>,
    more: bool,
}

impl ListedIssue {
    fn from_value(v: &Value) -> Option<Self> {
        let descriptor = str_field(v, &["descriptor"]);
        let (cover_date, year_only) = listing_cover_date(v);
        Some(Self {
            id: entity_id(v, "issue")?,
            number: str_field(v, &["number"]).or_else(|| descriptor.clone())?,
            labelled: descriptor.as_deref().is_some_and(has_variant_bracket),
            cover_date,
            year_only,
        })
    }
}

/// The stored forms of an issue number in a listing, first listed first.
fn stored_numbers(listing: &[ListedIssue], wanted: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for e in listing {
        if issue_number_key(&descriptor_number(&e.number)) == wanted && !out.contains(&e.number) {
            out.push(e.number.clone());
        }
    }
    out
}

/// One series search result, reduced to what matching needs.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct SeriesRow {
    id: String,
    name: String,
    year_began: Option<i32>,
    year_ended: Option<i32>,
    publisher: Option<String>,
    publishing_format: Option<String>,
    binding: Option<String>,
    language: Option<String>,
    issue_count: Option<i32>,
}

impl SeriesRow {
    fn from_value(v: &Value) -> Option<Self> {
        let s = summary_from_series(v);
        Some(Self {
            id: entity_id(v, "series")?,
            name: s.name?,
            year_began: s.year_began,
            year_ended: int_field(v, &["year_ended", "year_end"]).map(|n| n as i32),
            publisher: s.publisher,
            publishing_format: s.publishing_format,
            binding: s.binding,
            language: s.language,
            issue_count: int_field(v, &["issue_count", "count_of_issues"]).map(|n| n as i32),
        })
    }

    fn summary(&self) -> SeriesSummary {
        SeriesSummary {
            name: Some(self.name.clone()),
            year_began: self.year_began,
            publisher: self.publisher.clone(),
            publishing_format: self.publishing_format.clone(),
            binding: self.binding.clone(),
            language: self.language.clone(),
        }
    }

    fn format(&self) -> GcdFormat {
        gcd_format(self.publishing_format.as_deref(), self.binding.as_deref())
    }

    /// Whether the series was running around `year`. One year of slack
    /// either way: cover dates run ahead of sale dates.
    fn may_hold_year(&self, year: i32) -> bool {
        self.year_began.is_none_or(|b| b <= year + 1)
            && self.year_ended.is_none_or(|e| e >= year - 1)
    }

    /// Distance of the start year from a wanted one; `0` when there is none
    /// to compare with, so it doesn't disturb the later sort keys.
    fn year_distance(&self, year: Option<i32>) -> i32 {
        match (year, self.year_began) {
            (Some(y), Some(b)) => (y - b).abs(),
            (Some(_), None) => i32::MAX,
            (None, _) => 0,
        }
    }

    fn candidate(&self) -> SeriesCandidate {
        SeriesCandidate {
            source: Source::Gcd,
            external_url: canonical_url(Source::Gcd, "series", &self.id),
            external_id: self.id.clone(),
            name: self.name.clone(),
            year: self.year_began,
            publisher: self.publisher.clone(),
            issue_count: self.issue_count,
            cover_image_url: None,
            deck: None,
            alternate_cover_urls: Vec::new(),
            // WP-5.6: GCD's own publishing format (TPB vs ongoing) beats
            // the name heuristic.
            format: self
                .format()
                .match_hint()
                .or_else(|| crate::metadata::title_norm::infer_format_from_title(&self.name, None))
                .map(str::to_owned),
        }
    }
}

/// A `Format` label [`gcd_format`] gives a book that collects other issues.
fn is_collected_label(format: &str) -> bool {
    crate::metadata::title_norm::classify_format(format)
        == Some(crate::metadata::title_norm::FormatClass::Collected)
}

fn row_number_key(row: &Value) -> String {
    issue_number_of(row)
        .map(|n| issue_number_key(&n))
        .unwrap_or_default()
}

/// The rows of one number lookup → a candidate per base issue, its
/// variants' covers as alternates.
fn rows_to_candidates(
    rows: &[Value],
    series_id: &str,
    summary: &SeriesSummary,
) -> Vec<IssueCandidate> {
    rows.iter()
        .filter(|r| variant_parent_id(r).is_none())
        .filter_map(|r| {
            let mut c = issue_list_to_candidate(r)?;
            c.series_external_id = Some(series_id.to_owned());
            c.series_name = summary.name.clone().or(c.series_name);
            c.series_year = summary.year_began.or(c.series_year);
            if let Some(hint) = gcd_format(
                summary.publishing_format.as_deref(),
                summary.binding.as_deref(),
            )
            .match_hint()
            {
                c.format = Some(hint.to_owned());
            }
            for v in rows {
                if variant_parent_id(v).as_deref() == Some(c.external_id.as_str())
                    && let Some(url) = cover_url(v)
                    // A variant without a scan of its own repeats the base's.
                    && !c
                        .cover_image_url
                        .iter()
                        .chain(&c.alternate_cover_urls)
                        .any(|u| stable_url(u) == stable_url(&url))
                {
                    c.alternate_cover_urls.push(url);
                }
            }
            Some(c)
        })
        .collect()
}

/// `{origin, target, bond_type}` → the series on the `other` side.
fn bond_to_ref(bond: &Value, other: &str, kind: RelationshipKind) -> Option<ProviderSeriesRef> {
    let s = bond.get(other).filter(|s| s.is_object())?;
    let id = entity_id(s, "series")?;
    let name = str_field(s, SERIES_NAME_KEYS)?;
    let year = int_field(s, YEAR_BEGAN_KEYS).map(|y| y as i32);
    // Every bond type GCD defines today is a "… numbering continues".
    let continues = bond
        .get("bond_type")
        .and_then(|t| str_field(t, &["name"]))
        .is_some_and(|t| t.contains("continue"));
    Some(ProviderSeriesRef {
        source: Source::Gcd,
        url: canonical_url(Source::Gcd, "series", &id),
        id,
        label: match year {
            Some(y) => format!("{name} ({y})"),
            None => name.clone(),
        },
        name,
        year,
        kind: continues.then_some(kind),
    })
}

/// Fold what only v1 publishes into a v2 mapping: `editing` annotations
/// (v2 lists "Dan Buckley" without saying "publisher") and the
/// character text GCD renders with first-appearance and death notes and
/// with the characters indexers entered as records rather than text.
fn fold_v1_annotations(m: &mut GenericMetadata, v1: &Value) {
    if let Some(raw) = str_field(v1, &["editing"]) {
        let staff: Vec<String> = parse_credit_names(&raw)
            .into_iter()
            .filter(|(_, notes)| !is_editor_note(notes))
            .map(|(name, _)| name)
            .collect();
        m.credits.retain(|c| {
            c.role != "Editor" || !staff.iter().any(|n| n.eq_ignore_ascii_case(&c.name))
        });
    }
    let old = issue_detail_metadata(v1, "");
    if old.characters.len() + old.teams.len() >= m.characters.len() + m.teams.len() {
        m.characters = old.characters;
        m.teams = old.teams;
    }
}

/// Fold a v2 story record: GCD ids for its creators and characters,
/// characters the text didn't name, and what the story reprints.
fn fold_story_detail(m: &mut GenericMetadata, story: &Value) {
    let list = |key: &str| {
        story
            .get(key)
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    };
    for credit in list("credits") {
        let Some(creator) = credit.get("creator") else {
            continue;
        };
        let (Some(id), Some(raw)) = (entity_id(creator, "creator"), str_field(creator, &["name"]))
        else {
            continue;
        };
        let Some((name, _)) = parse_credit_names(&raw).into_iter().next() else {
            continue;
        };
        for c in m
            .credits
            .iter_mut()
            .filter(|c| c.name.eq_ignore_ascii_case(&name) && c.identifiers.is_empty())
        {
            c.identifiers.push(Identifier::with_canonical_url(
                Source::Gcd,
                id.clone(),
                "person",
            ));
        }
    }
    for entry in list("characters") {
        let Some(character) = entry.get("character") else {
            continue;
        };
        let (Some(id), Some(name)) = (
            entity_id(character, "character"),
            str_field(character, &["name"]),
        ) else {
            continue;
        };
        if m.teams.iter().any(|t| t.name.eq_ignore_ascii_case(&name)) {
            continue;
        }
        upsert_entity(&mut m.characters, name.clone(), false, false);
        if let Some(e) = m
            .characters
            .iter_mut()
            .find(|e| e.name.eq_ignore_ascii_case(&name))
            && e.identifiers.is_empty()
        {
            e.identifiers
                .push(Identifier::with_canonical_url(Source::Gcd, id, "character"));
        }
    }
    for r in list("reprint_origins") {
        push_reprint(m, &r);
    }
}

/// A `/reprints/` row whose target is this issue → what it reprints.
fn push_reprint(m: &mut GenericMetadata, row: &Value) {
    let Some(origin) = row.get("origin_issue").filter(|o| o.is_object()) else {
        return;
    };
    let (Some(id), Some(series)) = (
        entity_id(origin, "issue"),
        str_field(origin, &["series_name"]),
    ) else {
        return;
    };
    if m.source_external_id.as_deref() == Some(id.as_str())
        || m.reprints
            .iter()
            .any(|r| r.identifiers.iter().any(|i| i.id == id))
    {
        return;
    }
    let number = str_field(origin, &["descriptor"])
        .map(|d| descriptor_number(&d))
        .filter(|n| !n.is_empty());
    m.reprints.push(ReprintCandidate {
        label: match number {
            Some(n) => format!("{series} #{n}"),
            None => series,
        },
        identifiers: vec![Identifier::with_canonical_url(Source::Gcd, id, "issue")],
    });
}

// ───────── tolerant field access ─────────

const SERIES_NAME_KEYS: &[&str] = &["name", "series_name", "title"];
const YEAR_BEGAN_KEYS: &[&str] = &["year_began", "start_year", "year_start", "year"];
const SELF_URL_KEYS: &[&str] = &["api_url", "url", "resource_url", "self"];
const PUBLISHING_FORMAT_KEYS: &[&str] = &["publishing_format", "series_type", "format"];

/// First present (non-null) value among `keys`.
fn pick<'a>(v: &'a Value, keys: &[&str]) -> Option<&'a Value> {
    keys.iter().find_map(|k| v.get(*k).filter(|x| !x.is_null()))
}

fn non_empty(s: &str) -> Option<String> {
    let t = s.trim();
    (!t.is_empty()).then(|| t.to_owned())
}

/// First non-empty string among `keys`; numbers are stringified so a
/// field re-typed from `"1"` to `1` still reads. v2 sends names as
/// `{id, name}` and lists as arrays: an object reads as its `name`, an
/// array as its items joined with GCD's own `"; "`.
pub(crate) fn str_field(v: &Value, keys: &[&str]) -> Option<String> {
    keys.iter().find_map(|k| text_of(v.get(*k)?))
}

fn text_of(v: &Value) -> Option<String> {
    match v {
        Value::String(s) => non_empty(s),
        Value::Number(n) => Some(n.to_string()),
        Value::Object(o) => o.get("name").and_then(Value::as_str).and_then(non_empty),
        Value::Array(a) => {
            let items: Vec<String> = a.iter().filter_map(text_of).collect();
            (!items.is_empty()).then(|| items.join("; "))
        }
        _ => None,
    }
}

/// First integer among `keys`; numeric strings (`"1961"`, `"36.000"`)
/// are accepted.
pub(crate) fn int_field(v: &Value, keys: &[&str]) -> Option<i64> {
    keys.iter().find_map(|k| match v.get(*k)? {
        Value::Number(n) => n.as_i64().or_else(|| n.as_f64().map(|f| f.round() as i64)),
        Value::String(s) => {
            let t = s.trim();
            t.parse::<i64>()
                .ok()
                .or_else(|| t.parse::<f64>().ok().map(|f| f.round() as i64))
        }
        _ => None,
    })
}

/// Pull the numeric id out of a GCD API or site URL —
/// `…/api/series/1482/?format=json` or `…/series/1482/` → `"1482"`.
pub(crate) fn id_from_url(url: &str, entity: &str) -> Option<String> {
    let needle = format!("/{entity}/");
    let start = url.find(&needle)? + needle.len();
    let digits: String = url[start..]
        .chars()
        .take_while(|c| c.is_ascii_digit())
        .collect();
    (!digits.is_empty()).then_some(digits)
}

/// The record's own id: an explicit `id` / `<entity>_id` field, else
/// parsed from its self-link.
fn entity_id(v: &Value, entity: &str) -> Option<String> {
    let id_keys = ["id".to_owned(), format!("{entity}_id")];
    for k in &id_keys {
        match v.get(k.as_str()) {
            Some(Value::Number(n)) if n.as_u64().is_some() => return Some(n.to_string()),
            Some(Value::String(s)) if !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit()) => {
                return Some(s.clone());
            }
            _ => {}
        }
    }
    SELF_URL_KEYS
        .iter()
        .find_map(|k| v.get(*k)?.as_str().and_then(|u| id_from_url(u, entity)))
}

/// Id of a related record carried as a hyperlink, inline id, or
/// `{id}` / `{api_url}` object.
fn related_id(v: &Value, keys: &[&str], entity: &str) -> Option<String> {
    match pick(v, keys)? {
        Value::String(s) => id_from_url(s, entity)
            .or_else(|| s.bytes().all(|b| b.is_ascii_digit()).then(|| s.clone()))
            .filter(|s| !s.is_empty()),
        Value::Number(n) => Some(n.to_string()),
        obj @ Value::Object(_) => entity_id(obj, entity),
        _ => None,
    }
}

fn variant_parent_id(v: &Value) -> Option<String> {
    related_id(v, &["variant_of", "variant_of_url", "parent"], "issue")
}

/// Paged envelope items (`results`), or the body itself when a future
/// version returns a bare array. Anything else is "no results".
fn result_items(v: &Value) -> Vec<&Value> {
    match v {
        Value::Array(a) => a.iter().collect(),
        Value::Object(_) => match pick(v, &["results", "items", "data"]) {
            Some(Value::Array(a)) => a.iter().collect(),
            _ => Vec::new(),
        },
        _ => Vec::new(),
    }
}

fn has_next_page(v: &Value) -> bool {
    matches!(v.get("next"), Some(Value::String(s)) if !s.is_empty())
}

/// `"Fantastic Four (1961 series)"` → `("Fantastic Four", Some(1961))`.
/// A name without the suffix is returned unchanged.
pub(crate) fn split_series_display(raw: &str) -> (String, Option<i32>) {
    let t = raw.trim();
    if let Some(inner) = t.strip_suffix(')')
        && let Some(open) = inner.rfind('(')
    {
        let paren = inner[open + 1..].trim();
        let year_part = paren.strip_suffix("series").unwrap_or(paren).trim();
        if year_part.len() == 4
            && let Ok(y) = year_part.parse::<i32>()
        {
            return (inner[..open].trim_end().to_owned(), Some(y));
        }
    }
    (t.to_owned(), None)
}

/// The titles to search v2 for, in order, until one finds the exact
/// series. GCD drops or keeps a leading article case by case ("Flash" but
/// "The Boys"), and mostly spaces out a slash ("Batman / Superman") where
/// a folder name doesn't.
fn search_terms(name: &str) -> Vec<String> {
    let name = name.split_whitespace().collect::<Vec<_>>().join(" ");
    let fragment = search_name(&name);
    let mut out: Vec<String> = Vec::new();
    if name.contains(['/', '\\']) {
        let parts: Vec<&str> = name
            .split(['/', '\\'])
            .map(str::trim)
            .filter(|p| !p.is_empty())
            .collect();
        out.push(parts.join(" / "));
        out.push(parts.join("/"));
        out.push(fragment);
    } else {
        out.push(fragment);
        out.push(name);
    }
    let mut seen = HashSet::new();
    out.retain(|t| !t.is_empty() && seen.insert(t.to_lowercase()));
    out
}

/// The v1 search term for `name`. v1's name filter is a plain
/// `icontains`, so the term must be a *substring* of the series name as
/// GCD spells it:
///
/// - A leading `The` is dropped: GCD titles the 1987 Wally West run
///   `Flash`, which "The Flash" never matches, while "Flash" matches both
///   spellings and [`name_key`] (which also drops the article) still ranks
///   the exact run first.
/// - GCD's Apache front end rejects an encoded `/` (`%2F` → 404), so a
///   slashed title (`Batman/Superman`) searches on its longest slash-free
///   fragment; `icontains` still finds the real series and the matcher
///   scores the full name.
pub(crate) fn search_name(name: &str) -> String {
    let t = name.trim();
    let t = match t.split_once(char::is_whitespace) {
        Some((first, rest)) if first.eq_ignore_ascii_case("the") && !rest.trim().is_empty() => {
            rest.trim()
        }
        _ => t,
    };
    if !t.contains(['/', '\\']) {
        return t.to_owned();
    }
    t.split(['/', '\\'])
        .map(str::trim)
        .max_by_key(|s| s.chars().count())
        .unwrap_or_default()
        .to_owned()
}

/// Comparison key for "is this the exact series name": lowercase
/// alphanumeric words, leading article dropped.
pub(crate) fn name_key(raw: &str) -> String {
    let lower = raw.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty())
        .collect();
    let words = match words.split_first() {
        Some((&"the", rest)) if !rest.is_empty() => rest.to_vec(),
        _ => words,
    };
    words.join(" ")
}

/// The issue number from a GCD descriptor: `"1 [British]"` → `"1"`,
/// `"1 - Capítulo Uno"` → `"1"`, `"v2#3"` → `"3"`, `"[nn]"` stays.
/// Dual-numbered issues keep their primary number: `"42 (471) [Direct
/// Edition]"` → `"42"`, `"500 (71)"` → `"500"` (see
/// [`crate::metadata::matcher::split_legacy_number`]).
/// A bracketed plain number is the number GCD's indexers assigned to an
/// issue printed without one (`"[163]"` → `"163"`; Smash! is unnumbered
/// from #163 on), so it matches the local issue like a printed number.
pub(crate) fn descriptor_number(descriptor: &str) -> String {
    let mut s = descriptor.trim();
    if let Some((number, _)) = split_bracketed_number(s) {
        return number.to_owned();
    }
    if !s.starts_with('[')
        && let Some(i) = s.find(" [")
    {
        s = &s[..i];
    }
    if let Some(i) = s.find(" - ") {
        s = &s[..i];
    }
    // Volume-prefixed display (`v2#3`).
    if let Some(rest) = s.strip_prefix('v').or_else(|| s.strip_prefix('V'))
        && let Some((vol, num)) = rest.split_once('#')
        && !vol.is_empty()
        && vol.bytes().all(|b| b.is_ascii_digit())
    {
        s = num;
    }
    if let Some((primary, _)) = crate::metadata::matcher::split_legacy_number(s) {
        s = primary;
    }
    s.trim().to_owned()
}

/// The bracketed variant label of a descriptor:
/// `"100 [Cover B]"` → `"Cover B"`, `"[163] [Cover B]"` → `"Cover B"`.
/// `None` for a plain or indexer-assigned number.
fn descriptor_bracket(descriptor: &str) -> Option<String> {
    let t = descriptor.trim();
    let t = match split_bracketed_number(t) {
        Some((_, rest)) => rest,
        None if t.starts_with('[') => return None,
        None => t,
    };
    first_bracket_group(t).and_then(|g| non_empty(&g))
}

/// Whether a descriptor names a variant (`"1 [British]"`) rather than the
/// base issue. An indexer-assigned number (`"[163]"`) is not a variant
/// label; anything bracketed after it is.
fn has_variant_bracket(descriptor: &str) -> bool {
    let t = descriptor.trim();
    split_bracketed_number(t)
        .map_or(t, |(_, rest)| rest)
        .contains('[')
}

/// A descriptor that opens with a bracketed plain number (`"[163]"`,
/// `"[12.5] [Variant]"`) → the number and the rest. GCD brackets the
/// numbers its indexers assign to issues printed without one; `"[nn]"`
/// ("no number") and other bracketed text are not numbers.
fn split_bracketed_number(descriptor: &str) -> Option<(&str, &str)> {
    let (inner, rest) = descriptor.strip_prefix('[')?.split_once(']')?;
    let inner = inner.trim();
    let (whole, fraction) = inner.split_once('.').unwrap_or((inner, ""));
    let digits = |p: &str| p.bytes().all(|b| b.is_ascii_digit());
    (!whole.is_empty() && digits(whole) && digits(fraction) && !(inner.ends_with('.')))
        .then_some((inner, rest.trim_start()))
}

fn issue_number_key(raw: &str) -> String {
    canonical_issue_number(raw).to_ascii_lowercase()
}

fn summary_from_series(v: &Value) -> SeriesSummary {
    let raw_name = str_field(v, SERIES_NAME_KEYS);
    let (name, display_year) = match raw_name.as_deref() {
        Some(r) => {
            let (n, y) = split_series_display(r);
            (Some(n), y)
        }
        None => (None, None),
    };
    SeriesSummary {
        name,
        year_began: int_field(v, YEAR_BEGAN_KEYS)
            .map(|n| n as i32)
            .or(display_year),
        publisher: str_field(v, &["publisher"]).filter(|p| !p.contains("://")),
        publishing_format: str_field(v, PUBLISHING_FORMAT_KEYS),
        binding: str_field(v, &["binding"]),
        language: language_code(v),
    }
}

fn language_code(v: &Value) -> Option<String> {
    str_field(v, &["language", "language_code"]).map(|l| l.to_ascii_lowercase())
}

// ───────── dates ─────────

/// GCD `key_date` (`"1961-11-00"`, `"1867-00-00"`, `"2003-01"`).
/// `strict` requires a known month (day `00` → 1st); lenient falls back
/// to Jan 1 of the year so a candidate still carries its year for the
/// matcher's gate.
fn parse_key_date(raw: &str, strict: bool) -> Option<NaiveDate> {
    let mut parts = raw.trim().splitn(3, '-');
    let year: i32 = parts.next()?.trim().parse().ok()?;
    let month: u32 = parts
        .next()
        .and_then(|m| m.trim().parse().ok())
        .unwrap_or(0);
    let day: u32 = parts
        .next()
        .and_then(|d| d.trim().parse().ok())
        .unwrap_or(0);
    if month == 0 {
        return if strict {
            None
        } else {
            NaiveDate::from_ymd_opt(year, 1, 1)
        };
    }
    NaiveDate::from_ymd_opt(year, month, day.max(1))
        .or_else(|| NaiveDate::from_ymd_opt(year, month, 1))
}

/// A full `YYYY-MM-DD` only. GCD on-sale dates are often partial
/// (`"2003-01"`, `"2003-01-00"`); a partial store date would invent a
/// day, so it stays empty.
fn parse_full_date(raw: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok()
}

const MONTHS: &[(&str, u32)] = &[
    ("january", 1),
    ("jan", 1),
    ("february", 2),
    ("feb", 2),
    ("march", 3),
    ("mar", 3),
    ("april", 4),
    ("apr", 4),
    ("may", 5),
    ("june", 6),
    ("jun", 6),
    ("july", 7),
    ("jul", 7),
    ("august", 8),
    ("aug", 8),
    ("september", 9),
    ("sept", 9),
    ("sep", 9),
    ("october", 10),
    ("oct", 10),
    ("november", 11),
    ("nov", 11),
    ("december", 12),
    ("dec", 12),
];

/// GCD's free-text cover `publication_date` → `(year, month, day)`:
/// `"November 1961"`, `"5 March 1977"`, `"March 5, 1977"`,
/// `"January-February 2003"` (first month), `"Spring 1962"` / `"1867"` /
/// `"março de 2024"` (year only). English month names only — other
/// languages fall back to the year.
pub(crate) fn parse_publication_date(raw: &str) -> Option<(i32, Option<u32>, Option<u32>)> {
    let lower = raw.to_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    let year = tokens.iter().rev().find_map(|t| {
        (t.len() == 4)
            .then(|| t.parse::<i32>().ok())
            .flatten()
            .filter(|y| (1800..=2200).contains(y))
    })?;
    let month_at = tokens.iter().position(|t| {
        MONTHS
            .iter()
            .any(|(name, _)| *t == *name || (t.len() > 3 && name.starts_with(*t)))
    });
    let month = month_at.and_then(|i| {
        let t = tokens[i];
        MONTHS
            .iter()
            .find(|(name, _)| t == *name || (t.len() > 3 && name.starts_with(t)))
            .map(|(_, m)| *m)
    });
    let day = month_at.and_then(|i| {
        let as_day = |t: &str| {
            (t.len() <= 2)
                .then(|| t.parse::<u32>().ok())
                .flatten()
                .filter(|d| (1..=31).contains(d))
        };
        let before = i.checked_sub(1).and_then(|j| as_day(tokens[j]));
        let after = tokens.get(i + 1).and_then(|t| as_day(t));
        before.or(after)
    });
    Some((year, month, day))
}

/// Cover date of an issue-ish payload. The printed `publication_date`
/// is the cover date proper; GCD's `key_date` is a sortable stand-in
/// that, for modern books, is often the on-sale day. `strict` (detail
/// mapping) requires month precision; lenient (search candidates)
/// accepts a bare year as Jan 1 so the matcher's year gate still works.
fn cover_date_of(v: &Value, strict: bool) -> Option<NaiveDate> {
    let from_pub = str_field(v, &["publication_date", "cover_date"])
        .and_then(|p| parse_publication_date(&p))
        .and_then(|(y, m, d)| match m {
            Some(m) => NaiveDate::from_ymd_opt(y, m, d.unwrap_or(1))
                .or_else(|| NaiveDate::from_ymd_opt(y, m, 1)),
            None => None,
        });
    from_pub
        .or_else(|| str_field(v, &["key_date"]).and_then(|d| parse_key_date(&d, strict)))
        .or_else(|| {
            if strict {
                return None;
            }
            str_field(v, &["publication_date", "cover_date"])
                .and_then(|p| parse_publication_date(&p))
                .and_then(|(y, _, _)| NaiveDate::from_ymd_opt(y, 1, 1))
        })
}

/// Cover date of an overview row for an issue listing, and whether it is
/// year-only. A month-less date (`"1991"`, key date `"1991-00-00"`) keeps
/// its year as Jan 1 but is flagged, so coverage compares it by year —
/// read as January it is 7 months from an August annual and conflicts.
fn listing_cover_date(row: &Value) -> (Option<NaiveDate>, bool) {
    match cover_date_of(row, true) {
        Some(d) => (Some(d), false),
        None => {
            let lenient = cover_date_of(row, false);
            (lenient, lenient.is_some())
        }
    }
}

// ───────── scalar normalisation ─────────

/// `"0.10 USD"` / `"2.99 USD; 3.99 CAD"` → `0.10` (the first listed
/// price is the primary market's); `"40,90 BRL"` → `40.90`. Non-decimal
/// prices (`"9d [0-0-9 GBP]"`, `"[none]"`) → `None`. The currency has no
/// Folio slot.
fn parse_price(raw: &str) -> Option<f64> {
    let first = raw.split(';').next()?.trim();
    let token = first.split_whitespace().next()?;
    let normalised = if token.contains(',') && !token.contains('.') {
        token.replace(',', ".")
    } else {
        token.replace(',', "")
    };
    normalised
        .parse::<f64>()
        .ok()
        .filter(|p| p.is_finite() && *p >= 0.0)
}

/// GCD's free-text `rating` → the ComicInfo `AgeRating` vocabulary. The
/// normaliser lives with the ladder (it also reads the rating a
/// `series.json` declares); GCD's behaviour is unchanged.
pub(crate) use crate::library::age_rating::from_publisher_text as map_rating;

/// GCD `isbn` (`"978-1-58240-711-1; 1-58240-711-6"`) → the first valid
/// ISBN-10/13, digits (and a trailing `X`) only.
pub(crate) fn normalize_isbn(raw: &str) -> Option<String> {
    raw.split([';', ','])
        .map(|part| {
            part.chars()
                .filter(|c| c.is_ascii_digit() || *c == 'X' || *c == 'x')
                .collect::<String>()
                .to_ascii_uppercase()
        })
        .find(|s| {
            (s.len() == 13 && s.bytes().all(|b| b.is_ascii_digit()))
                || (s.len() == 10 && s[..9].bytes().all(|b| b.is_ascii_digit()))
        })
}

/// GCD `barcode` → identifier: UPC-A (12 digits, optionally + a 2/5-digit
/// add-on → 14/17) as `upc`; EAN-13 (13, +2/+5 → 15/18) as `gtin`, or
/// `isbn` when it is a Bookland EAN (978/979) and no ISBN is recorded.
fn barcode_identifier(raw: &str, has_isbn: bool) -> Option<Identifier> {
    let digits: String = raw
        .split(';')
        .next()?
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    match digits.len() {
        12 | 14 | 17 => Some(Identifier::new(Source::Upc, digits)),
        13 | 15 | 18 => {
            if !has_isbn && (digits.starts_with("978") || digits.starts_with("979")) {
                Some(Identifier::new(Source::Isbn, digits[..13].to_owned()))
            } else {
                Some(Identifier::new(Source::Gtin, digits))
            }
        }
        _ => None,
    }
}

/// GCD's series `publishing_format` (+ `binding` fallback) normalised.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct GcdFormat {
    /// Metron-vocabulary series type (`"Ongoing Series"`,
    /// `"Trade Paperback"`, …) → `series.series_type`.
    pub(crate) series_type: Option<&'static str>,
    /// ComicInfo `Format` label; `None` for an ongoing series (matches
    /// the Metron mapping — a plain ongoing book carries no `Format`).
    pub(crate) format: Option<&'static str>,
}

impl GcdFormat {
    /// The WP-5.6 matcher hint: the format label, else the series type
    /// (both understood by `title_norm::classify_format`).
    pub(crate) fn match_hint(self) -> Option<&'static str> {
        self.format.or(self.series_type)
    }
}

/// `"was ongoing series"`, `"Collected Editions; Was Ongoing Series"`,
/// `"limited series"`, `"one-shot"`, `"graphic novel"` … Collected
/// markers win over the run type (the Invincible TPB series is
/// `"Collected Editions; Was Ongoing Series"`). A `hardcover` binding
/// upgrades a collected format; a bare binding is only a fallback
/// (`softcover`/`squarebound` alone are ambiguous — prestige singles use
/// them too — and are ignored).
pub(crate) fn gcd_format(publishing_format: Option<&str>, binding: Option<&str>) -> GcdFormat {
    let pf = publishing_format.unwrap_or_default().to_lowercase();
    let bind = binding.unwrap_or_default().to_lowercase();
    let hard = bind.contains("hardcover") || bind.contains("hard cover");
    let collected = |series_type, format| GcdFormat {
        series_type: Some(series_type),
        format: Some(format),
    };
    if pf.contains("omnibus") {
        return collected("Omnibus", "Omnibus");
    }
    if pf.contains("graphic novel") {
        return collected("Graphic Novel", "Graphic Novel");
    }
    if pf.contains("hardcover") || pf.contains("hard cover") {
        return collected("Hard Cover", "Hardcover");
    }
    if pf.contains("collected edition")
        || pf.contains("trade paperback")
        || pf.contains("collection")
        || pf.contains("tpb")
    {
        return if hard {
            collected("Hard Cover", "Hardcover")
        } else {
            collected("Trade Paperback", "TPB")
        };
    }
    if pf.contains("one-shot") || pf.contains("one shot") {
        return collected("One-Shot", "One-Shot");
    }
    if pf.contains("limited series")
        || pf.contains("mini-series")
        || pf.contains("miniseries")
        || pf.contains("maxi-series")
    {
        return collected("Limited Series", "Limited Series");
    }
    if pf.contains("annual") {
        return collected("Annual Series", "Annual");
    }
    if pf.contains("ongoing") {
        return GcdFormat {
            series_type: Some("Ongoing Series"),
            format: None,
        };
    }
    if hard {
        return collected("Hard Cover", "Hardcover");
    }
    if bind.contains("trade paperback") {
        return collected("Trade Paperback", "TPB");
    }
    GcdFormat::default()
}

/// `brand_emblem` → imprint, only when it is a distinct line under the
/// publisher (`"Vertigo"` under DC). Rejected: the publisher's own
/// emblem (`"Image"` under Image), abbreviations (`"MC"`), and
/// promotional emblems carrying digits (`"Skybound Five Years
/// 2010-2015"`).
pub(crate) fn imprint_from_brand(brand: &str, publisher: Option<&str>) -> Option<String> {
    let first = brand.split(';').next()?.trim();
    if first.chars().count() <= 3 || first.chars().any(|c| c.is_ascii_digit()) {
        return None;
    }
    if let Some(p) = publisher {
        let (b, p) = (name_key(first), name_key(p));
        let b_core = b.trim_end_matches(" comics").trim_end_matches(" comic");
        let p_core = p.trim_end_matches(" comics").trim_end_matches(" comic");
        if b_core.is_empty() || p_core.contains(b_core) || b_core.contains(p_core) {
            return None;
        }
    }
    non_empty(first)
}

/// Words that mark a variant-name fragment as a description rather than
/// a person (`"Retailer Variant"`, `"Image Tribute Cover"`).
const VARIANT_STOP_WORDS: &[&str] = &[
    "cover",
    "covers",
    "variant",
    "edition",
    "printing",
    "print",
    "exclusive",
    "incentive",
    "retailer",
    "regular",
    "standard",
    "virgin",
    "sketch",
    "blank",
    "foil",
    "newsstand",
    "direct",
    "wraparound",
    "connecting",
    "color",
    "colour",
    "black",
    "white",
    "line",
    "art",
    "box",
    "set",
    "image",
    "marvel",
    "dc",
    "tribute",
    "anniversary",
    "convention",
    "comics",
    "comic",
    "store",
    "con",
    "photo",
    "movie",
    "game",
    "homage",
    "party",
    "british",
    "canadian",
    "price",
    "whitman",
    "second",
    "third",
    "fourth",
    "fifth",
    "sdcc",
    "nycc",
];

const NAME_PARTICLES: &[&str] = &[
    "de", "da", "del", "della", "di", "van", "von", "der", "la", "le",
];

/// Plausible personal name: 2–4 words, capitalised (particles excepted),
/// letters plus `.`/`'`/`-` only, no description words.
fn person_like(s: &str) -> bool {
    let words: Vec<&str> = s.split_whitespace().collect();
    if !(2..=4).contains(&words.len()) {
        return false;
    }
    words.iter().enumerate().all(|(i, w)| {
        let lower = w.to_lowercase();
        let lower_trim = lower.trim_matches(|c: char| !c.is_alphanumeric());
        if VARIANT_STOP_WORDS.contains(&lower_trim) {
            return false;
        }
        if !w
            .chars()
            .all(|c| c.is_alphabetic() || matches!(c, '.' | '\'' | '-' | '’'))
        {
            return false;
        }
        let first_upper = w.chars().next().is_some_and(char::is_uppercase);
        first_upper || (i > 0 && i < words.len() - 1 && NAME_PARTICLES.contains(&lower_trim))
    })
}

/// The cover artist named in a GCD `variant_name`, when unambiguous:
/// `"… Color Cover - Cory Walker"` → `Cory Walker`, `"Cover B by Ryan
/// Ottley"` → `Ryan Ottley`, `"Chris Giarrusso Cover"` →
/// `Chris Giarrusso`. `"Cover A"`, `"Retailer Variant"`, `"Image Tribute
/// Cover"`, `"2nd Printing"` → `None`.
pub(crate) fn parse_variant_artist(variant_name: &str) -> Option<String> {
    let t = variant_name.trim();
    if let Some((_, right)) = t.rsplit_once(" - ") {
        let right = right.trim();
        return person_like(right).then(|| right.to_owned());
    }
    if let Some(i) = t.to_lowercase().rfind(" by ") {
        let right = t[i + 4..].trim();
        return person_like(right).then(|| right.to_owned());
    }
    let lower = t.to_lowercase();
    for suffix in [" variant cover", " virgin cover", " cover", " variant"] {
        if lower.ends_with(suffix) {
            let left = t[..t.len() - suffix.len()].trim();
            return person_like(left).then(|| left.to_owned());
        }
    }
    None
}

// ───────── free-text credit / character parsing ─────────

/// Split on `sep` at bracket depth 0 (both `()` and `[]` nest).
fn split_top_level(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth: i32 = 0;
    let mut cur = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' => {
                depth = (depth - 1).max(0);
                cur.push(c);
            }
            c if c == sep && depth == 0 => {
                out.push(std::mem::take(&mut cur));
            }
            c => cur.push(c),
        }
    }
    out.push(cur);
    out.into_iter()
        .map(|p| p.trim().to_owned())
        .filter(|p| !p.is_empty())
        .collect()
}

/// `(text with every bracketed group removed, lowercased annotations)`.
fn strip_annotations(s: &str) -> (String, String) {
    let mut depth: i32 = 0;
    let mut text = String::new();
    let mut notes = String::new();
    for c in s.chars() {
        match c {
            '(' | '[' => {
                depth += 1;
                if depth > 0 {
                    notes.push(' ');
                }
            }
            ')' | ']' => depth = (depth - 1).max(0),
            c if depth == 0 => text.push(c),
            c => notes.push(c),
        }
    }
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    (text, notes.to_ascii_lowercase())
}

/// Content of every top-level `(...)` group, lowercased.
fn paren_groups(s: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut depth: i32 = 0;
    let mut start = None;
    for (i, c) in s.char_indices() {
        match c {
            '(' => {
                if depth == 0 {
                    start = Some(i + 1);
                }
                depth += 1;
            }
            '[' => depth += 1,
            ')' | ']' => {
                depth -= 1;
                if depth == 0
                    && c == ')'
                    && let Some(st) = start.take()
                {
                    out.push(s[st..i].trim().to_lowercase());
                }
                depth = depth.max(0);
            }
            _ => {}
        }
    }
    out
}

/// Content of the first top-level `[...]` group, if any.
fn first_bracket_group(s: &str) -> Option<String> {
    let mut depth: i32 = 0;
    let mut start = None;
    for (i, c) in s.char_indices() {
        match c {
            '[' if depth == 0 => {
                start = Some(i + 1);
                depth += 1;
            }
            '[' | '(' => depth += 1,
            ']' | ')' => {
                depth -= 1;
                if depth == 0
                    && c == ']'
                    && let Some(st) = start
                {
                    return Some(s[st..i].to_owned());
                }
            }
            _ => {}
        }
    }
    None
}

const NON_NAMES: &[&str] = &[
    "none",
    "?",
    "various",
    "typeset",
    "uncredited",
    "unknown",
    "n/a",
    "anonymous",
];

/// One GCD credit string (`"Stan Lee (signed as …); Sol Brodsky ? (see
/// notes)"`) → `(name, annotations)` pairs. Dropped: placeholders
/// (`None`, `[none]`, `?`, `typeset`, `various`, `anonymous`) and
/// uncertain credits — a trailing `?` or a `(?)` group — which GCD uses
/// for unconfirmed attributions; Folio would rather omit than assert
/// them. `[as Pen Name]` / `(signed as …)` keep the real name.
pub(crate) fn parse_credit_names(raw: &str) -> Vec<(String, String)> {
    split_top_level(raw, ';')
        .into_iter()
        .filter_map(|tok| {
            let (name, notes) = strip_annotations(&tok);
            let name = strip_studio(name.trim()).to_owned();
            if name.is_empty()
                || name.starts_with('?')
                || name.ends_with('?')
                || NON_NAMES.contains(&name.to_ascii_lowercase().as_str())
                || paren_groups(&tok).iter().any(|g| g == "?")
            {
                return None;
            }
            Some((name, notes))
        })
        .collect()
}

/// `"VC's Joe Caramagna"` → `"Joe Caramagna"`: v2 names a letterer the
/// way the book credits them, studio first.
fn strip_studio(name: &str) -> &str {
    match name.split_once(' ') {
        Some((studio, person))
            if (studio.ends_with("'s") || studio.ends_with("’s")) && person.contains(' ') =>
        {
            person.trim()
        }
        _ => name,
    }
}

fn push_credit(out: &mut Vec<CreditCandidate>, name: String, role: &str) {
    if out
        .iter()
        .any(|c| c.role == role && c.name.eq_ignore_ascii_case(&name))
    {
        return;
    }
    let ordinal = Some(out.len() as i32);
    out.push(CreditCandidate {
        name,
        role: role.to_owned(),
        ordinal,
        identifiers: Vec::new(),
    });
}

fn story_type(story: &Value) -> String {
    match pick(story, &["type", "story_type"]) {
        Some(Value::String(s)) => s.trim().to_ascii_lowercase(),
        Some(obj @ Value::Object(_)) => str_field(obj, &["name"])
            .unwrap_or_default()
            .to_ascii_lowercase(),
        _ => String::new(),
    }
}

fn stories(v: &Value) -> Vec<&Value> {
    let mut out: Vec<&Value> = match pick(v, &["story_set", "stories", "sequences"]) {
        Some(Value::Array(a)) => a.iter().filter(|s| s.is_object()).collect(),
        _ => Vec::new(),
    };
    out.sort_by_key(|s| int_field(s, &["sequence_number", "sequence"]).unwrap_or(i64::MAX));
    out
}

fn is_comic_story(s: &Value) -> bool {
    story_type(s) == "comic story"
}

/// Story page count in thousandths (`"22.000"` → 22000) for ranking.
fn story_pages(s: &Value) -> i64 {
    match pick(s, &["page_count", "pages"]) {
        Some(Value::Number(n)) => (n.as_f64().unwrap_or(0.0) * 1000.0) as i64,
        Some(Value::String(t)) => (t.trim().parse::<f64>().unwrap_or(0.0) * 1000.0) as i64,
        _ => 0,
    }
}

/// The issue's main story: the longest comic story (first on a tie) —
/// the same pick as the overview's `longest_story`.
fn main_story<'a>(comic_stories: &[&'a Value]) -> Option<&'a Value> {
    comic_stories
        .iter()
        .copied()
        .enumerate()
        .max_by_key(|(i, s)| (story_pages(s), std::cmp::Reverse(*i)))
        .map(|(_, s)| s)
}

const STORY_ROLES: &[(&[&str], &str)] = &[
    (&["script", "writer", "writers"], "Writer"),
    (&["pencils", "penciller", "pencillers"], "Penciller"),
    (&["inks", "inker", "inkers"], "Inker"),
    (&["colors", "colours", "colorist"], "Colorist"),
    (&["letters", "letterer"], "Letterer"),
    (&["editing", "editor"], "Editor"),
];

/// Credits of one comic story into `out`.
fn push_story_credits(out: &mut Vec<CreditCandidate>, story: &Value) {
    for (keys, role) in STORY_ROLES {
        if let Some(raw) = str_field(story, keys) {
            for (name, _) in parse_credit_names(&raw) {
                push_credit(out, name, role);
            }
        }
    }
}

/// Whether an issue-level `editing` entry is an editor: no annotation, or
/// one that says so.
fn is_editor_note(notes: &str) -> bool {
    let n = notes.trim();
    n.is_empty() || n == "credited" || n.contains("editor")
}

/// Credits across the issue: issue-level editors + every comic story's
/// script/pencils/inks/colors/letters/editing + the cover's
/// pencils/inks as `CoverArtist`. Roles land in the ComicInfo
/// vocabulary [`crate::metadata::provider::canonicalize_role`] emits.
fn collect_credits(v: &Value) -> Vec<CreditCandidate> {
    let mut out = Vec::new();
    // Issue-level `editing` mixes editors with production staff
    // ("Drew Gill (art director)", "Jim Valentino (publisher)"); keep
    // only plain or editor-annotated names.
    if let Some(raw) = str_field(v, &["editing_credits", "editing", "editor"]) {
        for (name, notes) in parse_credit_names(&raw) {
            if is_editor_note(&notes) {
                push_credit(&mut out, name, "Editor");
            }
        }
    }
    for story in stories(v) {
        let ty = story_type(story);
        if ty == "cover" {
            for key in ["pencils", "inks"] {
                if let Some(raw) = str_field(story, &[key]) {
                    for (name, _) in parse_credit_names(&raw) {
                        push_credit(&mut out, name, "CoverArtist");
                    }
                }
            }
            continue;
        }
        if ty == "comic story" {
            push_story_credits(&mut out, story);
        }
    }
    out
}

fn entity(name: String, first: bool, died: bool) -> EntityCandidate {
    EntityCandidate {
        name,
        identifiers: Vec::new(),
        is_first_appearance: first,
        died_in_issue: died.then_some(true),
        disbanded_in_issue: None,
        position_in_arc: None,
    }
}

fn upsert_entity(list: &mut Vec<EntityCandidate>, name: String, first: bool, died: bool) {
    if let Some(e) = list.iter_mut().find(|e| e.name.eq_ignore_ascii_case(&name)) {
        e.is_first_appearance |= first;
        if died {
            e.died_in_issue = Some(true);
        }
    } else {
        list.push(entity(name, first, died));
    }
}

fn is_first_appearance(notes: &str) -> bool {
    notes.contains("first appearance")
        || notes.contains("first full appearance")
        || notes.contains("introduction")
}

/// `(death)` / `(…, death)` — but not `(death in flashforward)`,
/// `(apparent death)` or `(death of …)`.
fn is_death(seg: &str) -> bool {
    paren_groups(seg)
        .iter()
        .flat_map(|g| g.split(',').map(str::trim).collect::<Vec<_>>())
        .any(|n| n == "death" || n == "dies")
}

fn usable_entity_name(name: &str) -> bool {
    let l = name.to_ascii_lowercase();
    !(name.is_empty()
        || name.starts_with('?')
        || l.starts_with("unnamed")
        || NON_NAMES.contains(&l.as_str()))
}

/// GCD's free-text `characters` field →
/// `(characters, teams)`. Grammar (best effort):
/// `Team [Member [Alter Ego]; Member]; Character [Alter Ego] (notes)`.
/// A bracket group holding several members (or nested brackets) marks
/// its head as a **team**; a single plain bracket is an alter ego.
/// `Label: …` prefixes (`VILLAINS:`) are dropped. `(first appearance)`
/// / `(introduction)` set the first-appearance flag, `(death)` the
/// died-in-issue flag.
pub(crate) fn parse_characters(raw: &str) -> (Vec<EntityCandidate>, Vec<EntityCandidate>) {
    let mut characters = Vec::new();
    let mut teams = Vec::new();
    for seg in split_top_level(raw, ';') {
        let seg = strip_label(&seg);
        let (head, notes) = strip_annotations(seg);
        if !usable_entity_name(&head) {
            continue;
        }
        let first = is_first_appearance(&notes);
        match first_bracket_group(seg) {
            Some(group) if group.contains(';') || group.contains('[') => {
                upsert_entity(&mut teams, head, first, false);
                for member in split_top_level(&group, ';') {
                    let (m_name, m_notes) = strip_annotations(&member);
                    if usable_entity_name(&m_name) {
                        upsert_entity(
                            &mut characters,
                            m_name,
                            is_first_appearance(&m_notes),
                            is_death(&member),
                        );
                    }
                }
            }
            _ => upsert_entity(&mut characters, head, first, is_death(seg)),
        }
    }
    (characters, teams)
}

/// Drop a short leading `Label:` (`"VILLAINS: Doctor Doom"`).
fn strip_label(seg: &str) -> &str {
    let cut = seg.find(['[', '(']).unwrap_or(seg.len());
    if let Some(colon) = seg[..cut].find(':') {
        let label = &seg[..colon];
        if label.split_whitespace().count() <= 3 && label.len() <= 25 {
            return seg[colon + 1..].trim();
        }
    }
    seg
}

fn title_case(s: &str) -> String {
    s.split_whitespace()
        .map(|w| {
            let mut c = w.chars();
            match c.next() {
                Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn split_list(raw: &str) -> Vec<String> {
    split_top_level(raw, ';')
        .into_iter()
        .map(|s| strip_annotations(&s).0)
        .filter(|s| !s.is_empty())
        .collect()
}

fn dedup_ci(items: Vec<String>) -> Vec<String> {
    let mut seen = HashSet::new();
    items
        .into_iter()
        .filter(|s| seen.insert(s.to_ascii_lowercase()))
        .collect()
}

// ───────── mapping ─────────

fn issue_number_of(v: &Value) -> Option<String> {
    // The overview's `number` repeats the descriptor's annotations
    // (`"42 (471)"`, `"500 [Director's Cut]"`), so it gets the same
    // cleanup.
    str_field(v, &["number", "issue_number"])
        .or_else(|| str_field(v, &["descriptor"]))
        .map(|n| descriptor_number(&n))
        .filter(|n| !n.is_empty())
}

/// The series name on an issue record: v1's `series_name`, v2's inline
/// `series` object (never v1's `series` hyperlink).
fn issue_series_name(v: &Value) -> Option<String> {
    str_field(v, &["series_name", "series"]).filter(|n| !n.contains("://"))
}

fn issue_list_to_candidate(v: &Value) -> Option<IssueCandidate> {
    let external_id = entity_id(v, "issue")?;
    let (series_name, series_year) = match issue_series_name(v) {
        Some(raw) => {
            let (n, y) = split_series_display(&raw);
            (Some(n), y)
        }
        None => (None, None),
    };
    Some(IssueCandidate {
        source: Source::Gcd,
        external_url: canonical_url(Source::Gcd, "issue", &external_id),
        external_id,
        issue_number: issue_number_of(v),
        name: str_field(v, &["title"]),
        cover_date: cover_date_of(v, false),
        format: series_name
            .as_deref()
            .and_then(|n| crate::metadata::title_norm::infer_format_from_title(n, None))
            .map(str::to_owned),
        series_name,
        series_year,
        series_external_id: related_id(v, &["series", "series_url"], "series"),
        cover_image_url: cover_url(v),
        alternate_cover_urls: Vec::new(),
    })
}

fn cover_url(v: &Value) -> Option<String> {
    match pick(v, &["cover", "cover_url", "image", "cover_image"])? {
        Value::String(s) => non_empty(s).filter(|s| s.starts_with("http")),
        obj @ Value::Object(_) => str_field(obj, &["url", "large", "medium"]),
        _ => None,
    }
}

/// A variant issue detail → gallery row: label from `variant_name` (or
/// the descriptor bracket), artist parsed from it when unambiguous, the
/// variant's own GCD id + barcode as identifiers.
fn variant_candidate(v: &Value, requested_id: &str) -> VariantCoverCandidate {
    let id = entity_id(v, "issue").unwrap_or_else(|| requested_id.to_owned());
    let label = str_field(v, &["variant_name"])
        .or_else(|| str_field(v, &["descriptor"]).and_then(|d| descriptor_bracket(&d)));
    let mut identifiers = vec![Identifier::with_canonical_url(Source::Gcd, id, "issue")];
    if let Some(b) = str_field(v, &["barcode", "upc"]).and_then(|b| barcode_identifier(&b, true)) {
        identifiers.push(b);
    }
    VariantCoverCandidate {
        artist_name: label.as_deref().and_then(parse_variant_artist),
        label,
        identifiers,
        image_url: cover_url(v),
    }
}

/// Pure issue-detail mapping (no I/O). The client enriches the result
/// with the cached series summary ([`apply_series_summary`]) and the
/// variant list.
pub(crate) fn issue_detail_metadata(v: &Value, requested_id: &str) -> GenericMetadata {
    let external_id = entity_id(v, "issue").unwrap_or_else(|| requested_id.to_owned());
    let mut identifiers = vec![Identifier::with_canonical_url(
        Source::Gcd,
        external_id.clone(),
        "issue",
    )];
    let isbn = str_field(v, &["isbn"]).and_then(|i| normalize_isbn(&i));
    if let Some(isbn) = isbn.clone() {
        identifiers.push(Identifier::new(Source::Isbn, isbn));
    }
    if let Some(id) =
        str_field(v, &["barcode", "upc"]).and_then(|b| barcode_identifier(&b, isbn.is_some()))
    {
        identifiers.push(id);
    }
    let (series_name, series_year) = match issue_series_name(v) {
        Some(raw) => {
            let (n, y) = split_series_display(&raw);
            (Some(n), y)
        }
        None => (None, None),
    };
    let all_stories = stories(v);
    let comic_stories: Vec<&Value> = all_stories
        .iter()
        .copied()
        .filter(|s| is_comic_story(s))
        .collect();
    let main = main_story(&comic_stories);

    // Summary: the main story's synopsis first, then the other comic
    // stories' (anthologies), in sequence order.
    let mut synopses: Vec<String> = Vec::new();
    if let Some(m) = main
        && let Some(s) = str_field(m, &["synopsis", "summary"])
    {
        synopses.push(s);
    }
    for s in &comic_stories {
        if main.is_some_and(|m| std::ptr::eq(m, *s)) {
            continue;
        }
        if let Some(syn) = str_field(s, &["synopsis", "summary"]) {
            synopses.push(syn);
        }
    }
    let description = (!synopses.is_empty()).then(|| synopses.join("\n\n"));

    let (mut characters, mut teams) = (Vec::new(), Vec::new());
    // Characters from the comic stories; the cover only when the issue
    // has no indexed story (avoids "first cover appearance" noise).
    let char_sources: Vec<&Value> = if comic_stories.is_empty() {
        all_stories
            .iter()
            .copied()
            .filter(|s| story_type(s) == "cover")
            .collect()
    } else {
        comic_stories.clone()
    };
    for s in char_sources {
        if let Some(raw) = str_field(s, &["characters", "appearing_characters"]) {
            let (c, t) = parse_characters(&raw);
            for e in c {
                upsert_entity(
                    &mut characters,
                    e.name,
                    e.is_first_appearance,
                    e.died_in_issue == Some(true),
                );
            }
            for e in t {
                upsert_entity(&mut teams, e.name, e.is_first_appearance, false);
            }
        }
    }

    let genres = dedup_ci(
        comic_stories
            .iter()
            .filter_map(|s| str_field(s, &["genre", "genres"]))
            .flat_map(|g| split_list(&g))
            .map(|g| title_case(&g))
            .collect(),
    );
    // Issue keywords + every comic story's keywords.
    let tags = dedup_ci(
        std::iter::once(v)
            .chain(comic_stories.iter().copied())
            .filter_map(|s| str_field(s, &["keywords", "tags"]))
            .flat_map(|k| split_list(&k))
            .collect(),
    );

    GenericMetadata {
        series_name,
        series_external_id: related_id(v, &["series", "series_url"], "series"),
        year_began: series_year,
        volume: int_field(v, &["volume"])
            .filter(|n| *n > 0)
            .map(|n| n as i32),
        issue_number: issue_number_of(v),
        title: str_field(v, &["title"]).or_else(|| main.and_then(|s| str_field(s, &["title"]))),
        cover_date: cover_date_of(v, true),
        store_date: str_field(v, &["on_sale_date", "store_date"]).and_then(|d| parse_full_date(&d)),
        description,
        notes: str_field(v, &["notes"]),
        credits: collect_credits(v),
        characters,
        teams,
        genres,
        tags,
        cover_image_url: cover_url(v),
        identifiers,
        age_rating: str_field(v, &["rating", "age_rating"]).and_then(|r| map_rating(&r)),
        page_count: int_field(v, &["page_count", "pages"])
            .filter(|n| *n > 0)
            .map(|n| n as i32),
        price: str_field(v, &["price"]).and_then(|p| parse_price(&p)),
        source_provider: Some(Source::Gcd),
        source_url: canonical_url(Source::Gcd, "issue", &external_id),
        source_external_id: Some(external_id),
        fetched_at: Some(Utc::now()),
        ..Default::default()
    }
}

/// Fold the cached series summary into an issue mapping: series
/// name/year when the issue lacked them, publisher (the indicia
/// publisher as a fallback), imprint from the brand emblem, language,
/// series type and format.
pub(crate) fn apply_series_summary(m: &mut GenericMetadata, v: &Value, summary: &SeriesSummary) {
    if m.series_name.is_none() {
        m.series_name = summary.name.clone();
    }
    if m.year_began.is_none() {
        m.year_began = summary.year_began;
    }
    m.publisher = summary
        .publisher
        .clone()
        .or_else(|| str_field(v, &["indicia_publisher"]));
    m.imprint = str_field(v, &["brand_emblems", "brand_emblem", "brand"])
        .and_then(|b| imprint_from_brand(&b, m.publisher.as_deref()));
    m.language_code = summary.language.clone();
    let f = gcd_format(
        summary.publishing_format.as_deref(),
        summary.binding.as_deref(),
    );
    m.series_type = f.series_type.map(str::to_owned);
    m.format = f.format.map(str::to_owned);
}

/// Pure series-detail mapping.
pub(crate) fn series_detail_metadata(v: &Value, requested_id: &str) -> GenericMetadata {
    let external_id = entity_id(v, "series").unwrap_or_else(|| requested_id.to_owned());
    let summary = summary_from_series(v);
    let f = gcd_format(
        summary.publishing_format.as_deref(),
        summary.binding.as_deref(),
    );
    GenericMetadata {
        series_name: summary.name,
        series_type: f.series_type.map(str::to_owned),
        format: f.format.map(str::to_owned),
        year_began: summary.year_began,
        year_end: int_field(v, &["year_ended", "year_end"]).map(|n| n as i32),
        publisher: summary.publisher,
        notes: str_field(v, &["notes"]),
        language_code: summary.language,
        identifiers: vec![Identifier::with_canonical_url(
            Source::Gcd,
            external_id.clone(),
            "series",
        )],
        source_provider: Some(Source::Gcd),
        source_url: canonical_url(Source::Gcd, "series", &external_id),
        source_external_id: Some(external_id),
        fetched_at: Some(Utc::now()),
        ..Default::default()
    }
}

// ───────── entity records (profiles) ─────────

/// The record kinds [`GcdClient::fetch_entity`] reads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GcdEntityKind {
    Creator,
    Character,
    /// A team.
    Group,
}

impl GcdEntityKind {
    fn route(self) -> &'static str {
        match self {
            Self::Creator => "creators",
            Self::Character => "characters",
            Self::Group => "groups",
        }
    }
}

/// A GCD creator, character or group, for the entity profile pages.
/// Fields a kind doesn't carry stay empty.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GcdEntityRecord {
    pub id: String,
    pub name: String,
    /// Creator biography, character / group description.
    pub description: Option<String>,
    /// Other names the record is indexed under.
    pub aliases: Vec<String>,
    /// As precise as GCD has it: `"1917-08-28"`, `"1917-08"`, `"1917"`.
    pub born: Option<String>,
    pub died: Option<String>,
    pub country: Option<String>,
    pub awards: Vec<String>,
    /// Groups a character belongs to.
    pub teams: Vec<String>,
    /// Characters in a group.
    pub members: Vec<String>,
    pub universe: Option<String>,
    pub first_published: Option<i32>,
}

impl GcdClient {
    /// One creator / character / group record, by GCD id.
    pub async fn fetch_entity(
        &self,
        kind: GcdEntityKind,
        id: &str,
    ) -> ProviderResult<GcdEntityRecord> {
        let v = self.v2(&[kind.route(), id], &[]).await?;
        entity_record(&v, id)
            .ok_or_else(|| ProviderError::InvalidResponse("GCD record has no name".into()))
    }
}

fn entity_record(v: &Value, requested_id: &str) -> Option<GcdEntityRecord> {
    let name = str_field(v, &["gcd_official_name", "name"])?;
    let names = |key: &str| -> Vec<String> {
        let list = v.get(key).and_then(Value::as_array);
        dedup_ci(list.into_iter().flatten().filter_map(text_of).collect())
    };
    let date = |key: &str| {
        let d = v.get(key)?;
        // "?" marks an uncertain part; an uncertain date isn't shown.
        str_field(d, &["value"]).filter(|s| !s.contains('?'))
    };
    let mut aliases = names("name_details");
    aliases.retain(|a| !a.eq_ignore_ascii_case(&name));
    let awards = v
        .get("awards")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|a| {
            // Most awards leave their own title as "[no name]".
            let award = str_field(a, &["name"])
                .filter(|n| !n.starts_with('['))
                .or_else(|| str_field(a, &["award"]))?;
            Some(match int_field(a, &["year"]) {
                Some(y) if !award.contains(&y.to_string()) => format!("{award} ({y})"),
                _ => award,
            })
        })
        .collect();
    Some(GcdEntityRecord {
        id: requested_id.to_owned(),
        description: str_field(v, &["bio", "description"]),
        aliases,
        born: date("birth_date"),
        died: date("death_date"),
        country: str_field(v, &["birth_country"]).map(|c| country_name(&c)),
        awards: dedup_ci(awards),
        teams: names("group_memberships"),
        members: names("members"),
        universe: str_field(v, &["universe"]),
        first_published: int_field(v, &["year_first_published"])
            .filter(|y| *y > 0)
            .map(|y| y as i32),
        name,
    })
}

/// GCD's country code as the name the other providers use; a code outside
/// the list is shown as it is.
fn country_name(code: &str) -> String {
    match code.to_ascii_lowercase().as_str() {
        "ar" => "Argentina",
        "au" => "Australia",
        "at" => "Austria",
        "be" => "Belgium",
        "br" => "Brazil",
        "ca" => "Canada",
        "cl" => "Chile",
        "cn" => "China",
        "hr" => "Croatia",
        "cu" => "Cuba",
        "dk" => "Denmark",
        "fi" => "Finland",
        "fr" => "France",
        "de" => "Germany",
        "gr" => "Greece",
        "hu" => "Hungary",
        "in" => "India",
        "ie" => "Ireland",
        "il" => "Israel",
        "it" => "Italy",
        "jp" => "Japan",
        "mx" => "Mexico",
        "nl" => "Netherlands",
        "nz" => "New Zealand",
        "no" => "Norway",
        "ph" => "Philippines",
        "pl" => "Poland",
        "pt" => "Portugal",
        "ru" => "Russia",
        "rs" => "Serbia",
        "za" => "South Africa",
        "kr" => "South Korea",
        "es" => "Spain",
        "se" => "Sweden",
        "ch" => "Switzerland",
        "tr" => "Turkey",
        "uk" | "gb" => "United Kingdom",
        "us" => "United States",
        "uy" => "Uruguay",
        _ => return code.to_ascii_uppercase(),
    }
    .to_owned()
}

/// The body of an unconditional detail fetch.
fn fresh_payload(f: ConditionalFetch) -> ProviderResult<GenericMetadata> {
    match f {
        ConditionalFetch::Fresh { payload, .. } => Ok(*payload),
        ConditionalFetch::NotModified => Err(ProviderError::InvalidResponse(
            "GCD answered 304 to an unconditional request".into(),
        )),
    }
}

// ───────── Trait impl ─────────

#[async_trait]
impl MetadataProvider for GcdClient {
    fn id(&self) -> Source {
        Source::Gcd
    }

    async fn health_check(&self) -> ProviderResult<QuotaSnapshot> {
        // A no-match name search: exercises Basic auth (GCD rejects bad
        // credentials even on read-only routes) and the envelope parse
        // without pulling a payload.
        let query = [
            ("name", "__folio_health_check__".to_owned()),
            ("page_size", "1".to_owned()),
        ];
        let _ = self.v2(&["series"], &query).await?;
        self.quota().await
    }

    async fn quota(&self) -> ProviderResult<QuotaSnapshot> {
        let mut redis = self.inner.redis.clone();
        let (hour_remaining, hour_ttl) = rate_limit::snapshot(&mut redis, &self.inner.hour_bucket)
            .await
            .map_err(|e| ProviderError::Transport(format!("redis: {e}")))?;
        let (day_remaining, day_ttl) = rate_limit::snapshot(&mut redis, &self.inner.day_bucket)
            .await
            .map_err(|e| ProviderError::Transport(format!("redis: {e}")))?;
        let seconds_until_reset = match (hour_ttl, day_ttl) {
            (0, 0) => Some(0),
            (0, d) => Some(d),
            (h, 0) => Some(h),
            (h, d) => Some(h.min(d)),
        };
        Ok(QuotaSnapshot {
            provider: Source::Gcd,
            remaining_hour: Some(hour_remaining),
            remaining_day: Some(day_remaining),
            seconds_until_reset,
        })
    }

    async fn search_series(&self, query: &SeriesQuery) -> ProviderResult<Vec<SeriesCandidate>> {
        let name = query.name.split_whitespace().collect::<Vec<_>>().join(" ");
        let terms = search_terms(&name);
        let Some(first) = terms.first() else {
            return Ok(Vec::new());
        };
        let want = name_key(&name);
        let has_exact = |rows: &[SeriesRow]| rows.iter().any(|r| name_key(&r.name) == want);
        // A common title has dozens of namesakes, so ask with the start
        // year first; only without an exact title there does the year-less
        // search run (an off-by-one local year, which `pre_filter_series`
        // tolerates). A slashed title is rare enough to go without.
        let mut searches: Vec<(&str, Option<i32>)> = Vec::new();
        if query.year.is_some() && !name.contains(['/', '\\']) {
            searches.push((first, query.year));
        }
        searches.extend(terms.iter().map(|t| (t.as_str(), None)));
        let mut rows: Vec<SeriesRow> = Vec::new();
        for (term, year) in searches {
            match self.series_rows(term, year).await {
                Ok(more) => {
                    for r in more {
                        if !rows.iter().any(|x| x.id == r.id) {
                            rows.push(r);
                        }
                    }
                }
                // Keep the earlier results when the widening fails.
                Err(e) if !rows.is_empty() => {
                    tracing::debug!(error = %e, "gcd: wider series search failed; keeping results");
                    break;
                }
                Err(e) => return Err(e),
            }
            if has_exact(&rows) {
                break;
            }
        }
        let publisher = query.publisher.as_deref().map(name_key);
        rows.sort_by_key(|r| {
            (
                name_key(&r.name) != want,
                r.year_distance(query.year),
                publisher.is_some() && r.publisher.as_deref().map(name_key) != publisher,
                r.language.as_deref() != Some("en"),
            )
        });
        rows.truncate(query.limit.clamp(1, 100) as usize);
        let mut out = Vec::with_capacity(rows.len());
        for r in rows {
            // Free: the row already is the summary issue lookups need.
            self.store_summary(&r.id, &r.summary()).await;
            out.push(r.candidate());
        }
        Ok(out)
    }

    async fn fill_series_covers(&self, candidates: &mut [SeriesCandidate]) {
        for c in candidates
            .iter_mut()
            .filter(|c| c.cover_image_url.is_none())
            .take(SERIES_COVER_CAP)
        {
            c.cover_image_url = self.series_cover(&c.external_id).await;
        }
    }

    async fn search_issue(&self, query: &IssueQuery) -> ProviderResult<Vec<IssueCandidate>> {
        let number = canonical_issue_number(&query.issue_number);
        if number.is_empty() {
            return Ok(Vec::new());
        }
        if let Some(series_id) = query.series_external_id.as_deref() {
            return self.search_issue_narrowed(series_id, &number).await;
        }
        let Some(name) = query
            .series_name
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        else {
            return Ok(Vec::new());
        };
        let limit = query.limit.clamp(1, 100) as usize;
        self.search_issue_broad(query, name, &number, limit).await
    }

    async fn fetch_series(&self, external_id: &str) -> ProviderResult<GenericMetadata> {
        fresh_payload(self.fetch_series_conditional(external_id, None).await?)
    }

    async fn fetch_issue(&self, external_id: &str) -> ProviderResult<GenericMetadata> {
        fresh_payload(self.fetch_issue_conditional(external_id, None).await?)
    }

    async fn fetch_series_conditional(
        &self,
        external_id: &str,
        validators: Option<&Validators>,
    ) -> ProviderResult<ConditionalFetch> {
        let Some((v, validators)) = self.v2_detail("series", external_id, validators).await? else {
            return Ok(ConditionalFetch::NotModified);
        };
        self.store_summary(external_id, &summary_from_series(&v))
            .await;
        let mut m = series_detail_metadata(&v, external_id);
        let bonds = self.series_bonds(external_id).await;
        let complete = bonds.is_some();
        m.related_series = bonds.unwrap_or_default();
        Ok(self
            .finish_detail("series", external_id, m, validators, complete)
            .await)
    }

    async fn fetch_issue_conditional(
        &self,
        external_id: &str,
        validators: Option<&Validators>,
    ) -> ProviderResult<ConditionalFetch> {
        let Some((v, validators)) = self.v2_detail("issues", external_id, validators).await? else {
            return Ok(ConditionalFetch::NotModified);
        };
        let (m, complete) = self.issue_metadata(&v, external_id).await;
        Ok(self
            .finish_detail("issues", external_id, m, validators, complete)
            .await)
    }

    fn enumerates_series_issues(&self) -> bool {
        true
    }

    async fn list_series_issues(
        &self,
        series_external_id: &str,
        opts: &IssueListOpts,
    ) -> ProviderResult<ProviderSeriesIssues> {
        self.list_issues(series_external_id, opts).await
    }

    async fn list_series_issue_numbers(
        &self,
        series_external_id: &str,
    ) -> ProviderResult<Vec<String>> {
        let (listing, _) = self
            .series_listing(series_external_id, LIST_PAGE_CAP)
            .await?;
        let mut seen = HashSet::new();
        Ok(listing
            .iter()
            .map(|e| canonical_issue_number(&descriptor_number(&e.number)))
            .filter(|n| !n.is_empty() && seen.insert(n.clone()))
            .collect())
    }

    async fn fetch_cover(&self, url: &str) -> ProviderResult<Vec<u8>> {
        // files1.comics.org CDN — no auth, no rate-limit slot. https-only
        // + magic-sniffed like every provider cover (SE-6). When the CDN
        // answers with a Cloudflare challenge the shared fetch path
        // remembers it and this returns `CoverUnavailable` (no retries),
        // so the apply records a clean skip.
        crate::metadata::writers::fetch_cover_bytes(url)
            .await
            .map_err(ProviderError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn id_from_url_handles_api_and_site_links() {
        assert_eq!(
            id_from_url(
                "https://www.comics.org/api/series/1482/?format=json",
                "series"
            ),
            Some("1482".into())
        );
        assert_eq!(
            id_from_url("https://www.comics.org/issue/16556/", "issue"),
            Some("16556".into())
        );
        assert_eq!(
            id_from_url("https://www.comics.org/api/series/", "series"),
            None
        );
        assert_eq!(id_from_url("https://x/api/issue/9/", "series"), None);
    }

    #[test]
    fn series_display_name_splits_year() {
        assert_eq!(
            split_series_display("Fantastic Four (1961 series)"),
            ("Fantastic Four".into(), Some(1961))
        );
        assert_eq!(
            split_series_display("Saga (2012)"),
            ("Saga".into(), Some(2012))
        );
        assert_eq!(split_series_display("2000 AD"), ("2000 AD".into(), None));
        assert_eq!(
            split_series_display("Daredevil (Vol. 2)"),
            ("Daredevil (Vol. 2)".into(), None)
        );
    }

    #[test]
    fn descriptor_number_strips_variant_and_title_suffixes() {
        assert_eq!(descriptor_number("1"), "1");
        assert_eq!(descriptor_number("1 [British]"), "1");
        assert_eq!(descriptor_number("402 [Direct Edition]"), "402");
        assert_eq!(descriptor_number("1 - Capítulo Uno"), "1");
        assert_eq!(descriptor_number("v2#3"), "3");
        assert_eq!(descriptor_number("[nn]"), "[nn]");
        // Indexer-assigned numbers for unnumbered issues.
        assert_eq!(descriptor_number("[163]"), "163");
        assert_eq!(descriptor_number("[ 7 ]"), "7");
        assert_eq!(descriptor_number("[12.5]"), "12.5");
        assert_eq!(descriptor_number("[163] [Variant]"), "163");
        assert_eq!(descriptor_number("[Annual]"), "[Annual]");
        assert_eq!(descriptor_number("[3.]"), "[3.]");
        // The assigned number is not a variant label; a bracket after it is.
        assert!(!has_variant_bracket("[163]"));
        assert!(has_variant_bracket("[163] [Variant]"));
        assert!(has_variant_bracket("1 [British]"));
        assert!(!has_variant_bracket("12"));
        assert_eq!(descriptor_bracket("[163]"), None);
        assert_eq!(
            descriptor_bracket("[163] [Cover B]").as_deref(),
            Some("Cover B")
        );
        // Dual numbering (Fantastic Four 1998, GCD series 11218).
        assert_eq!(descriptor_number("42 (471) [Direct Edition]"), "42");
        assert_eq!(descriptor_number("70 (499) [Newsstand]"), "70");
        assert_eq!(descriptor_number("500 (71) [Direct Edition]"), "500");
        assert_eq!(descriptor_number("500 [Director's Cut]"), "500");
        assert_eq!(descriptor_number("605.1"), "605.1");
        assert_eq!(descriptor_number("1 (of 4)"), "1 (of 4)");
        assert_eq!(descriptor_number(""), "");
    }

    #[test]
    fn listing_cover_date_flags_year_only() {
        let v = json!({"publication_date": "1991", "key_date": "1991-00-00"});
        assert_eq!(
            listing_cover_date(&v),
            (NaiveDate::from_ymd_opt(1991, 1, 1), true)
        );
        let v = json!({"publication_date": "August 1991", "key_date": "1991-08-00"});
        assert_eq!(
            listing_cover_date(&v),
            (NaiveDate::from_ymd_opt(1991, 8, 1), false)
        );
        let v = json!({"publication_date": "January 1991"});
        assert_eq!(
            listing_cover_date(&v),
            (NaiveDate::from_ymd_opt(1991, 1, 1), false)
        );
        assert_eq!(listing_cover_date(&json!({})), (None, false));
    }

    #[test]
    fn key_dates_parse_strict_and_lenient() {
        assert_eq!(
            parse_key_date("1961-11-00", true),
            NaiveDate::from_ymd_opt(1961, 11, 1)
        );
        assert_eq!(parse_key_date("1867-00-00", true), None);
        assert_eq!(
            parse_key_date("1867-00-00", false),
            NaiveDate::from_ymd_opt(1867, 1, 1)
        );
        assert_eq!(parse_key_date("garbage", false), None);
    }

    #[test]
    fn prices_and_ratings_map_conservatively() {
        assert_eq!(parse_price("0.10 USD"), Some(0.10));
        assert_eq!(parse_price("2.99 USD; 3.99 CAD"), Some(2.99));
        assert_eq!(parse_price("9d [0-0-9 GBP]"), None);
        assert_eq!(parse_price("[none]"), None);
        assert_eq!(
            map_rating("Rated M / Mature").as_deref(),
            Some("Mature 17+")
        );
        assert_eq!(map_rating("Approved by the Comics Code Authority"), None);
    }

    #[test]
    fn credit_names_drop_placeholders_and_uncertain_credits() {
        let got = parse_credit_names(
            "Stan Lee (signed as Stan Lee [early- to mid-career]); Sol Brodsky ? (see notes); None; ? (photo); typeset",
        );
        let names: Vec<_> = got.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, vec!["Stan Lee"]);
        let got = parse_credit_names("Fiona Staples (credited) (signed as FS)");
        assert_eq!(got[0].0, "Fiona Staples");
        assert!(got[0].1.contains("credited"));
    }

    #[test]
    fn characters_split_teams_members_and_alter_egos() {
        let (chars, teams) = parse_characters(
            "Fantastic Four (introduction, origin) [The Human Torch [Johnny Storm]; Invisible Girl [Susan Storm]]; Mole Man [Harvey Elder] (introduction); Giganto (antagonist); Central City Police Department [Pete; unnamed members]; VILLAINS: Doctor Doom",
        );
        let team_names: Vec<_> = teams.iter().map(|t| t.name.as_str()).collect();
        assert_eq!(
            team_names,
            vec!["Fantastic Four", "Central City Police Department"]
        );
        assert!(teams[0].is_first_appearance);
        let char_names: Vec<_> = chars.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            char_names,
            vec![
                "The Human Torch",
                "Invisible Girl",
                "Mole Man",
                "Giganto",
                "Pete",
                "Doctor Doom"
            ]
        );
        let mole = chars.iter().find(|c| c.name == "Mole Man").unwrap();
        assert!(mole.is_first_appearance);
        // "first cover appearance" is not a first appearance.
        let (c, _) = parse_characters("Alana (featured) (first cover appearance of Alana)");
        assert!(!c[0].is_first_appearance);
    }

    #[test]
    fn issue_detail_maps_story_credits_and_issue_editor() {
        let v = json!({
            "api_url": "https://www.comics.org/api/issue/16556/?format=json",
            "series_name": "Fantastic Four (1961 series)",
            "number": "1",
            "volume": "1",
            "title": "",
            "key_date": "1961-11-00",
            "on_sale_date": "1961-08-08",
            "price": "0.10 USD",
            "page_count": "36.000",
            "editing": "Stan Lee (editor)",
            "rating": "Approved by the Comics Code Authority",
            "barcode": "",
            "isbn": "",
            "series": "https://www.comics.org/api/series/1482/?format=json",
            "keywords": "",
            "cover": "https://files1.comics.org//img/gcd/covers_by_id/21/w400/21867.jpg",
            "story_set": [
                {"type": "comic story", "sequence_number": 2, "title": "The Fantastic Four!",
                 "script": "Stan Lee", "pencils": "Jack Kirby", "inks": "George Klein; Sol Brodsky ? (see notes)",
                 "colors": "Stan Goldberg", "letters": "Artie Simek", "editing": "None",
                 "genre": "superhero", "characters": "Mole Man [Harvey Elder] (introduction)",
                 "synopsis": "A rocket trip."},
                {"type": "cover", "sequence_number": 0, "pencils": "Jack Kirby", "inks": "George Klein (see notes)",
                 "script": "Stan Lee", "characters": "", "genre": "superhero"}
            ]
        });
        let m = issue_detail_metadata(&v, "16556");
        assert_eq!(m.series_name.as_deref(), Some("Fantastic Four"));
        assert_eq!(m.year_began, Some(1961));
        assert_eq!(m.series_external_id.as_deref(), Some("1482"));
        assert_eq!(m.title.as_deref(), Some("The Fantastic Four!"));
        assert_eq!(m.cover_date, NaiveDate::from_ymd_opt(1961, 11, 1));
        assert_eq!(m.store_date, NaiveDate::from_ymd_opt(1961, 8, 8));
        assert_eq!(m.page_count, Some(36));
        assert_eq!(m.price, Some(0.10));
        assert_eq!(m.age_rating, None);
        assert_eq!(m.volume, Some(1));
        assert_eq!(m.genres, vec!["Superhero"]);
        let has =
            |name: &str, role: &str| m.credits.iter().any(|c| c.name == name && c.role == role);
        assert!(has("Stan Lee", "Editor"));
        assert!(has("Stan Lee", "Writer"));
        assert!(has("Jack Kirby", "Penciller"));
        assert!(has("Jack Kirby", "CoverArtist"));
        assert!(has("George Klein", "Inker"));
        assert!(has("George Klein", "CoverArtist"));
        assert!(!m.credits.iter().any(|c| c.name.contains("Brodsky")));
        assert_eq!(m.characters.len(), 1);
        assert!(m.characters[0].is_first_appearance);
        assert_eq!(m.identifiers.len(), 1);
        assert_eq!(m.identifiers[0].source, Source::Gcd);
    }

    #[test]
    fn issue_level_production_staff_are_not_editors() {
        let v = json!({
            "api_url": "https://www.comics.org/api/issue/1/",
            "editing": "Eric Stephenson (credited) (coordinator); Drew Gill (credited) (art director); Jane Doe (editor-in-chief)",
        });
        let m = issue_detail_metadata(&v, "1");
        let editors: Vec<_> = m.credits.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(editors, vec!["Jane Doe"]);
    }

    #[test]
    fn publication_dates_parse_to_cover_precision() {
        assert_eq!(
            parse_publication_date("November 1961"),
            Some((1961, Some(11), None))
        );
        assert_eq!(
            parse_publication_date("5 March 1977"),
            Some((1977, Some(3), Some(5)))
        );
        assert_eq!(
            parse_publication_date("March 5, 1977"),
            Some((1977, Some(3), Some(5)))
        );
        assert_eq!(
            parse_publication_date("January-February 2003"),
            Some((2003, Some(1), None))
        );
        assert_eq!(
            parse_publication_date("Spring 1962"),
            Some((1962, None, None))
        );
        assert_eq!(
            parse_publication_date("março de 2024"),
            Some((2024, None, None))
        );
        assert_eq!(
            parse_publication_date("Sept. 1985"),
            Some((1985, Some(9), None))
        );
        assert_eq!(parse_publication_date("[nd]"), None);
    }

    #[test]
    fn partial_dates_never_invent_precision() {
        // key_date partial forms.
        assert_eq!(
            parse_key_date("2003-01", true),
            NaiveDate::from_ymd_opt(2003, 1, 1)
        );
        assert_eq!(
            parse_key_date("2003-01-00", true),
            NaiveDate::from_ymd_opt(2003, 1, 1)
        );
        assert_eq!(parse_key_date("2003", true), None);
        // On-sale: only a full date becomes a store date.
        assert_eq!(parse_full_date("2003-01"), None);
        assert_eq!(parse_full_date("2003-01-00"), None);
        assert_eq!(
            parse_full_date("2003-01-22"),
            NaiveDate::from_ymd_opt(2003, 1, 22)
        );
        // The printed cover month beats a key date that is really the
        // on-sale day.
        let v = json!({"publication_date": "January 2003", "key_date": "2003-01-22"});
        assert_eq!(cover_date_of(&v, true), NaiveDate::from_ymd_opt(2003, 1, 1));
        // Unparseable publication date → key date.
        let v = json!({"publication_date": "Holiday 1985", "key_date": "1985-12-00"});
        assert_eq!(
            cover_date_of(&v, true),
            NaiveDate::from_ymd_opt(1985, 12, 1)
        );
        // Year-only: strict refuses, lenient keeps the year.
        let v = json!({"publication_date": "1867", "key_date": "1867-00-00"});
        assert_eq!(cover_date_of(&v, true), None);
        assert_eq!(
            cover_date_of(&v, false),
            NaiveDate::from_ymd_opt(1867, 1, 1)
        );
    }

    #[test]
    fn prices_parse_comma_decimals() {
        assert_eq!(parse_price("40,90 BRL"), Some(40.90));
        assert_eq!(parse_price("1,250.00 JPY"), Some(1250.0));
        assert_eq!(parse_price("[none] (see notes)"), None);
    }

    #[test]
    fn ratings_normalise_publisher_free_text() {
        let r = |s: &str| map_rating(s);
        assert_eq!(r("Rated T+").as_deref(), Some("Teen"));
        assert_eq!(r("T+").as_deref(), Some("Teen"));
        assert_eq!(r("Parental Advisory").as_deref(), Some("Teen"));
        assert_eq!(r("Marvel PSR").as_deref(), Some("Teen"));
        assert_eq!(r("PSR").as_deref(), Some("Teen"));
        assert_eq!(
            r("Suggested for Mature Readers").as_deref(),
            Some("Mature 17+")
        );
        assert_eq!(r("Rated M").as_deref(), Some("Mature 17+"));
        assert_eq!(r("Explicit Content").as_deref(), Some("Adults Only 18+"));
        assert_eq!(r("Ages 18+").as_deref(), Some("Adults Only 18+"));
        assert_eq!(r("Ages 12+").as_deref(), Some("Everyone 10+"));
        assert_eq!(r("16+").as_deref(), Some("Teen"));
        assert_eq!(r("All Ages").as_deref(), Some("Everyone"));
        assert_eq!(r("Rated E").as_deref(), Some("Everyone"));
        assert_eq!(r("Rating Pending").as_deref(), Some("Rating Pending"));
        assert_eq!(r("Approved by the Comics Code Authority"), None);
        assert_eq!(r("[none]"), None);
        assert_eq!(r("a sticker on the cover"), None);
    }

    #[test]
    fn isbn_and_barcode_normalise() {
        assert_eq!(
            normalize_isbn("978-1-58240-711-1; 1-58240-711-6").as_deref(),
            Some("9781582407111")
        );
        assert_eq!(
            normalize_isbn("0-87135-123-X").as_deref(),
            Some("087135123X")
        );
        assert_eq!(normalize_isbn("none"), None);
        let id =
            |raw: &str, has_isbn: bool| barcode_identifier(raw, has_isbn).map(|i| (i.source, i.id));
        assert_eq!(
            id("70985310507700111", false),
            Some((Source::Upc, "70985310507700111".to_owned()))
        );
        assert_eq!(
            id("9781582407111", false),
            Some((Source::Isbn, "9781582407111".to_owned()))
        );
        assert_eq!(
            id("9781582407111", true),
            Some((Source::Gtin, "9781582407111".to_owned()))
        );
        assert_eq!(
            id("4006381333931", false),
            Some((Source::Gtin, "4006381333931".to_owned()))
        );
        assert_eq!(id("12345", false), None);
    }

    #[test]
    fn publishing_format_normalises_for_series_type_and_matching() {
        let f = |pf: &str, b: &str| gcd_format(Some(pf), Some(b));
        let ongoing = f("was ongoing series", "saddle-stitched");
        assert_eq!(ongoing.series_type, Some("Ongoing Series"));
        assert_eq!(ongoing.format, None);
        assert_eq!(ongoing.match_hint(), Some("Ongoing Series"));
        let tpb = f("Collected Editions; Was Ongoing Series", "softcover");
        assert_eq!(
            (tpb.series_type, tpb.format),
            (Some("Trade Paperback"), Some("TPB"))
        );
        let hc = f("collected edition", "hardcover");
        assert_eq!(hc.format, Some("Hardcover"));
        assert_eq!(f("limited series", "").format, Some("Limited Series"));
        assert_eq!(f("one-shot", "").format, Some("One-Shot"));
        assert_eq!(f("", "Hardcover").format, Some("Hardcover"));
        assert_eq!(f("", "softcover"), GcdFormat::default());
        // Both hints classify on the matcher's side.
        use crate::metadata::title_norm::{FormatClass, classify_format};
        assert_eq!(classify_format("Ongoing Series"), Some(FormatClass::Single));
        assert_eq!(classify_format("TPB"), Some(FormatClass::Collected));
        assert_eq!(classify_format("Hardcover"), Some(FormatClass::Collected));
    }

    #[test]
    fn brand_emblem_becomes_imprint_only_when_distinct() {
        assert_eq!(imprint_from_brand("Image", Some("Image")), None);
        assert_eq!(imprint_from_brand("MC", Some("Marvel")), None);
        assert_eq!(
            imprint_from_brand("Skybound Five Years 2010-2015", Some("Image")),
            None
        );
        assert_eq!(imprint_from_brand("Marvel Comics", Some("Marvel")), None);
        assert_eq!(
            imprint_from_brand("Vertigo", Some("DC")).as_deref(),
            Some("Vertigo")
        );
        assert_eq!(
            imprint_from_brand("Skybound", Some("Image")).as_deref(),
            Some("Skybound")
        );
    }

    #[test]
    fn variant_artist_parses_only_unambiguous_names() {
        let a = |s: &str| parse_variant_artist(s);
        assert_eq!(
            a("2015 SDCC Exclusive Skybound 5th Anniversary Box Set Color Cover - Cory Walker")
                .as_deref(),
            Some("Cory Walker")
        );
        assert_eq!(a("Cover B by Ryan Ottley").as_deref(), Some("Ryan Ottley"));
        assert_eq!(
            a("Chris Giarrusso Cover").as_deref(),
            Some("Chris Giarrusso")
        );
        assert_eq!(
            a("Lorenzo De Felici Cover").as_deref(),
            Some("Lorenzo De Felici")
        );
        assert_eq!(a("Cover A"), None);
        assert_eq!(a("Retailer Variant"), None);
        assert_eq!(a("Image Tribute Cover"), None);
        assert_eq!(a("Wraparound Cover"), None);
        assert_eq!(a("2nd Printing"), None);
        assert_eq!(a("Ninth Printing - Amazon Prime video"), None);
        assert_eq!(a("Larry's Wonderful World of Comics Exclusive"), None);
    }

    #[test]
    fn credit_parser_handles_gcd_conventions() {
        let names = |raw: &str| -> Vec<String> {
            parse_credit_names(raw)
                .into_iter()
                .map(|(n, _)| n)
                .collect()
        };
        assert_eq!(
            names("Cory Walker (signed as CW [curly])"),
            vec!["Cory Walker"]
        );
        assert_eq!(names("Jack Kirby [as Jack Curtiss]"), vec!["Jack Kirby"]);
        assert_eq!(names("Jack Kirby (?); Steve Ditko"), vec!["Steve Ditko"]);
        assert_eq!(names("[none]"), Vec::<String>::new());
        assert_eq!(names("None (see notes)"), Vec::<String>::new());
        assert_eq!(names("Anonymous; ?"), Vec::<String>::new());
        assert_eq!(
            names("Robert Kirkman (credited); Cory Walker (credited) (layouts)"),
            vec!["Robert Kirkman", "Cory Walker"]
        );
    }

    #[test]
    fn character_deaths_flag_only_plain_death_notes() {
        let (c, _) = parse_characters(
            "David Hiles (second appearance, death in flashforward); Bob (death); Al (cameo, death)",
        );
        let died = |n: &str| c.iter().find(|e| e.name == n).unwrap().died_in_issue;
        assert_eq!(died("David Hiles"), None);
        assert_eq!(died("Bob"), Some(true));
        assert_eq!(died("Al"), Some(true));
    }

    #[test]
    fn main_story_is_the_longest_comic_story() {
        let v = json!({
            "api_url": "https://www.comics.org/api/issue/5/",
            "keywords": "Halloween",
            "story_set": [
                {"type": "comic story", "sequence_number": 1, "page_count": "6.000",
                 "title": "Backup", "synopsis": "Short one.", "keywords": "Ghosts; halloween"},
                {"type": "comic story", "sequence_number": 2, "page_count": "16.000",
                 "title": "Lead", "synopsis": "The big one."},
                {"type": "text story", "sequence_number": 3, "page_count": "2.000",
                 "title": "Prose", "synopsis": "Text page.", "script": "Someone Else"}
            ]
        });
        let m = issue_detail_metadata(&v, "5");
        assert_eq!(m.title.as_deref(), Some("Lead"));
        assert_eq!(m.description.as_deref(), Some("The big one.\n\nShort one."));
        assert_eq!(m.tags, vec!["Halloween", "Ghosts"]);
        assert!(!m.credits.iter().any(|c| c.name == "Someone Else"));
    }

    #[test]
    fn search_name_and_name_key() {
        assert_eq!(search_name("Batman/Superman"), "Superman");
        assert_eq!(search_name("Spider-Man/Deadpool"), "Spider-Man");
        assert_eq!(search_name("Saga"), "Saga");
        // GCD titles the 1987 run "Flash": the article would hide it from
        // an `icontains` search.
        assert_eq!(search_name("The Flash"), "Flash");
        assert_eq!(search_name("the  Amazing Spider-Man"), "Amazing Spider-Man");
        assert_eq!(search_name("The Batman/Superman"), "Superman");
        assert_eq!(search_name("The"), "The");
        assert_eq!(search_name("Theodore"), "Theodore");
        assert_eq!(name_key("The Amazing Spider-Man"), "amazing spider man");
        assert_eq!(name_key("Batman/Superman"), name_key("Batman / Superman"));
        assert_eq!(name_key("The"), "the");
    }

    #[test]
    fn series_summary_folds_publisher_fallback_imprint_and_format() {
        let v = json!({
            "brand_emblem": "Vertigo", "indicia_publisher": "DC Comics Inc.",
        });
        let mut m = GenericMetadata::default();
        apply_series_summary(
            &mut m,
            &v,
            &SeriesSummary {
                publisher: None,
                publishing_format: Some("limited series".into()),
                language: Some("en".into()),
                ..Default::default()
            },
        );
        assert_eq!(m.publisher.as_deref(), Some("DC Comics Inc."));
        assert_eq!(m.imprint.as_deref(), Some("Vertigo"));
        assert_eq!(m.series_type.as_deref(), Some("Limited Series"));
        assert_eq!(m.format.as_deref(), Some("Limited Series"));
        assert_eq!(m.language_code.as_deref(), Some("en"));
        let mut m = GenericMetadata::default();
        apply_series_summary(
            &mut m,
            &v,
            &SeriesSummary {
                publisher: Some("Vertigo".into()),
                ..Default::default()
            },
        );
        assert_eq!(
            m.imprint, None,
            "the publisher's own emblem is not an imprint"
        );
    }

    #[test]
    fn tolerant_reads_survive_renamed_and_retyped_fields() {
        // `year_began` renamed and re-typed, an unknown field added.
        let row = SeriesRow::from_value(&json!({
            "url": "https://www.comics.org/api/v2/series/63051/",
            "name": "Saga",
            "start_year": "2012",
            "brand_new_field": {"x": 1},
        }))
        .expect("row");
        assert_eq!((row.id.as_str(), row.year_began), ("63051", Some(2012)));
        // No recoverable id → skipped, not an error.
        assert!(SeriesRow::from_value(&json!({"name": "Orphan"})).is_none());
        // Envelope without `results` → empty, not an error.
        assert!(result_items(&json!({"detail": "x"})).is_empty());
        assert_eq!(result_items(&json!([{"a": 1}])).len(), 1);
    }

    #[test]
    fn search_terms_try_gcd_spellings() {
        assert_eq!(search_terms("Fantastic Four"), vec!["Fantastic Four"]);
        assert_eq!(search_terms("The  Boys"), vec!["Boys", "The Boys"]);
        assert_eq!(
            search_terms("Batman/Superman"),
            vec!["Batman / Superman", "Batman/Superman", "Superman"]
        );
        for n in ["The Boys", "Batman / Superman", "A", "/"] {
            assert!(search_terms(n).len() <= SEARCH_REQUEST_CAP as usize);
        }
        assert!(search_terms(" / ").is_empty());
    }

    #[test]
    fn text_fields_read_v2_objects_and_lists() {
        let v = json!({
            "indicia_publisher": {"id": 401, "name": "Marvel Worldwide Inc."},
            "editing_credits": ["Tom Brevoort", "", "Jake Thomas"],
            "keywords": [],
        });
        assert_eq!(
            str_field(&v, &["indicia_publisher"]).as_deref(),
            Some("Marvel Worldwide Inc.")
        );
        assert_eq!(
            str_field(&v, &["editing_credits"]).as_deref(),
            Some("Tom Brevoort; Jake Thomas")
        );
        assert_eq!(str_field(&v, &["keywords"]), None);
    }

    #[test]
    fn studio_prefixes_are_not_part_of_a_name() {
        let n = |s: &str| parse_credit_names(s).remove(0).0;
        assert_eq!(n("VC's Joe Caramagna"), "Joe Caramagna");
        assert_eq!(n("Comicraft’s Wes Abbott"), "Wes Abbott");
        // One word left over could be the studio's own name.
        assert_eq!(n("Mad's Studio"), "Mad's Studio");
        assert_eq!(n("Jack Kirby"), "Jack Kirby");
    }

    #[test]
    fn stored_numbers_find_gcd_spellings_of_a_number() {
        let e = |n: &str| ListedIssue {
            id: "1".into(),
            number: n.into(),
            ..Default::default()
        };
        let l = [e("41"), e("42 (471)"), e("[163]"), e("42"), e("42 (471)")];
        assert_eq!(stored_numbers(&l, "42"), vec!["42 (471)", "42"]);
        assert_eq!(stored_numbers(&l, "163"), vec!["[163]"]);
        assert!(stored_numbers(&l, "7").is_empty());
    }

    #[test]
    fn number_rows_become_one_candidate_with_its_variants_covers() {
        let row = |id: u32, base: Option<u32>, cover: &str| {
            json!({"id": id, "series": {"id": 70463, "name": "New Avengers"}, "number": "1",
                   "variant_of": base, "publication_date": "March 2013", "cover_url": cover})
        };
        let rows = [
            row(10, None, "https://c/10.jpg"),
            row(11, Some(10), "https://c/11.jpg"),
            // No scan of its own, and none at all.
            row(12, Some(10), "https://c/10.jpg"),
            row(13, Some(10), ""),
        ];
        let summary = SeriesSummary {
            name: Some("New Avengers".into()),
            year_began: Some(2013),
            publishing_format: Some("was ongoing series".into()),
            ..Default::default()
        };
        let c = rows_to_candidates(&rows, "70463", &summary);
        assert_eq!(c.len(), 1);
        assert_eq!(c[0].external_id, "10");
        assert_eq!(c[0].series_year, Some(2013));
        assert_eq!(c[0].format.as_deref(), Some("Ongoing Series"));
        assert_eq!(c[0].cover_image_url.as_deref(), Some("https://c/10.jpg"));
        assert_eq!(c[0].alternate_cover_urls, vec!["https://c/11.jpg"]);
    }

    #[test]
    fn v1_annotations_remove_staff_and_add_first_appearances() {
        let v2 = json!({
            "id": 1, "editing_credits": ["Jordan D. White", "Jay Bowen"],
            "stories": [{"type": {"id": 19, "name": "comic story"}, "characters": "Storm"}],
        });
        let mut m = issue_detail_metadata(&v2, "1");
        assert_eq!(m.credits.len(), 2);
        fold_v1_annotations(
            &mut m,
            &json!({
                "api_url": "https://www.comics.org/api/issue/1/",
                "editing": "Jordan D. White (credited) (editor); Jay Bowen (credited) (design)",
                "story_set": [{"type": "comic story",
                    "characters": "Storm [Ororo Munroe]; Major Corvo (first appearance)"}],
            }),
        );
        let editors: Vec<_> = m.credits.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(editors, vec!["Jordan D. White"]);
        assert_eq!(m.characters.len(), 2);
        assert!(m.characters[1].is_first_appearance);
    }

    #[test]
    fn story_records_add_gcd_ids_characters_and_reprints() {
        let mut m = issue_detail_metadata(
            &json!({
                "id": 5,
                "stories": [
                    {"type": {"name": "cover"}, "pencils": ["Jock"]},
                    {"type": {"name": "comic story"}, "script": ["Jonathan Hickman"],
                     "letters": ["VC's Joe Caramagna"], "characters": "Black Swan"},
                ],
            }),
            "5",
        );
        let story = json!({
            "id": 9,
            "credits": [
                {"creator": {"id": 22461, "name": "Jonathan Hickman"}, "role": "script"},
                {"creator": {"id": 14147, "name": "VC's Joe Caramagna"}, "role": "letters"},
            ],
            "characters": [
                {"character": {"id": 77, "name": "Black Swan"}, "role": null},
                {"character": {"id": 78, "name": "Lockjaw"}, "role": null},
            ],
            "reprint_origins": [
                {"id": 1, "origin_issue": {"id": 300, "descriptor": "12 [Direct]", "series_name": "Avengers"}},
                {"id": 2, "origin_issue": {"id": 300, "descriptor": "12", "series_name": "Avengers"}},
                {"id": 3, "origin_issue": {"id": 5, "descriptor": "1", "series_name": "Self"}},
                {"id": 4, "origin_issue": null},
            ],
        });
        fold_story_detail(&mut m, &story);
        let id_of = |n: &str| {
            let c = m.credits.iter().find(|c| c.name == n).expect(n);
            c.identifiers.first().map(|i| i.id.clone())
        };
        assert_eq!(id_of("Jonathan Hickman").as_deref(), Some("22461"));
        assert_eq!(id_of("Joe Caramagna").as_deref(), Some("14147"));
        assert_eq!(id_of("Jock"), None);
        let chars: Vec<_> = m
            .characters
            .iter()
            .map(|c| (c.name.as_str(), c.identifiers[0].id.as_str()))
            .collect();
        assert_eq!(chars, vec![("Black Swan", "77"), ("Lockjaw", "78")]);
        assert_eq!(m.reprints.len(), 1);
        assert_eq!(m.reprints[0].label, "Avengers #12");
        assert_eq!(m.reprints[0].identifiers[0].id, "300");
    }

    #[test]
    fn bonds_become_typed_series_links() {
        let bond = json!({
            "origin": {"id": 4613, "name": "WildC.A.T.s: Covert Action Teams", "year_began": 1992},
            "target": {"id": 7124, "name": "WildC.A.T.s", "year_began": 1995},
            "bond_type": {"id": 2, "name": "major_name_numbering_continues"},
        });
        let r = bond_to_ref(&bond, "target", RelationshipKind::ContinuedBy).unwrap();
        assert_eq!(r.id, "7124");
        assert_eq!(r.label, "WildC.A.T.s (1995)");
        assert_eq!(r.kind, Some(RelationshipKind::ContinuedBy));
        // A type Folio doesn't know stays an untyped link.
        let mut other = bond;
        other["bond_type"]["name"] = json!("shares_universe");
        assert_eq!(
            bond_to_ref(&other, "origin", RelationshipKind::Continues)
                .unwrap()
                .kind,
            None
        );
    }

    #[test]
    fn entity_records_read_creators_and_characters() {
        let r = entity_record(
            &json!({
                "id": 1, "gcd_official_name": "Jack Kirby", "bio": "", "birth_country": "us",
                "birth_date": {"value": "1917-08-28", "precision": "day"},
                "death_date": {"value": "1994?", "precision": "year"},
                "name_details": [{"id": 1, "name": "Jack Kirby"}, {"id": 2, "name": "Jack Curtiss"}],
                "awards": [{"id": 3, "award": {"id": 1, "name": "Inkpot Award"}, "name": "[no name]", "year": 1974}],
            }),
            "1",
        )
        .unwrap();
        assert_eq!(r.born.as_deref(), Some("1917-08-28"));
        assert_eq!(r.died, None, "an uncertain date is not shown");
        assert_eq!(r.country.as_deref(), Some("United States"));
        assert_eq!(r.aliases, vec!["Jack Curtiss"]);
        assert_eq!(r.awards, vec!["Inkpot Award (1974)"]);
        let c = entity_record(
            &json!({
                "id": 2, "name": "Storm", "description": "Weather.", "year_first_published": 1975,
                "universe": {"id": 1, "name": "Earth-616"},
                "group_memberships": [{"id": 4, "name": "X-Men"}],
            }),
            "2",
        )
        .unwrap();
        assert_eq!(c.first_published, Some(1975));
        assert_eq!(c.universe.as_deref(), Some("Earth-616"));
        assert_eq!(c.teams, vec!["X-Men"]);
    }
}
