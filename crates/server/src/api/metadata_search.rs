//! `/series/{slug}/metadata/*` and per-issue variants — search-and-poll
//! surface that feeds the `<MetadataMatchDialog>` (M5).
//!
//! Two endpoint shapes per scope:
//! - `POST .../metadata/search` enqueues a SearchSeries / SearchIssue
//!   apalis job (coalescing per-entity in Redis) and returns the
//!   `run_id`.
//! - `GET .../metadata/candidates` polls the run row + per-candidate
//!   detail. `?run_id=...` pins a specific run; without it, the
//!   latest run for the scope/entity is returned.
//!
//! ACL (audit 2026-11 E16): **reads** — search, lookup, candidates,
//! coverage hints, sync status, the proposed / composite diffs and batch
//! status / list — serve any caller with read access to the parent
//! library (admins short-circuit the visibility helper). **Writes** —
//! single and composite apply, batch create and batch apply, accept /
//! unaccept, pause / resume and the library-wide refresh — take
//! [`RequireAdmin`]: an apply rewrites shared series / issue rows and
//! provider ids and, in a writeback library, the archives themselves, so
//! a reader gets 403 (`auth.permission_denied`) before the handler runs.
//! (SE-3a previously gated only the `override_user_edits` force flag via
//! [`AdminGatedOverride`]; the apply bodies still parse through it, so
//! the flag keeps its own structural gate.) Every gated write records an
//! `audit_log` row in the handler; the queued single / batch applies add
//! the apply job's own row once it runs, with the admin as actor.

use axum::{
    Extension, Json,
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Response},
};
use entity::user::UserRole;
use entity::{issue, metadata_batch, metadata_match_outcome, metadata_run, series};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QueryOrder,
    QuerySelect,
};
use serde::{Deserialize, Serialize};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use super::error;
use crate::api::extractors::{
    AdminGatedOverride, OptionalValidated, OverridesUserEdits, Validated,
};
use crate::api::saved_views::BatchTargets;
use crate::auth::{CurrentUser, RequireAdmin};
use crate::jobs::{metadata_apply, metadata_search};
use crate::metadata::apply::{self, ApplyArgs, ApplyMode};
use crate::metadata::coverage;
use crate::metadata::diff::{self, DiffResp};
use crate::metadata::lookup::{self, LookupEntity};
use crate::metadata::matcher::{IssueQueryFacts, SeriesQueryFacts};
use crate::metadata::orchestrator;
use crate::metadata::refresh::{self, RefreshScope};
use crate::middleware::RequestContext;
use crate::state::AppState;
use server_macros::handler;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(search_series))
        .routes(routes!(lookup_series))
        .routes(routes!(candidates_series))
        .routes(routes!(coverage_hints_series))
        .routes(routes!(proposed_diff_series))
        .routes(routes!(composite_diff_series))
        .routes(routes!(composite_diff_issue))
        .routes(routes!(composite_apply_series))
        .routes(routes!(composite_apply_issue))
        .routes(routes!(apply_series))
        .routes(routes!(pause_series))
        .routes(routes!(resume_series))
        .routes(routes!(sync_selection))
        .routes(routes!(sync_status_series))
        .routes(routes!(search_issue))
        .routes(routes!(lookup_issue))
        .routes(routes!(candidates_issue))
        // POST + DELETE on one path → combined in a single routes!() call.
        .routes(routes!(accept_issue_metadata, unaccept_issue_metadata))
        .routes(routes!(proposed_diff_issue))
        .routes(routes!(apply_issue))
        .routes(routes!(refresh_library_metadata))
        .routes(routes!(create_series_batch))
        .routes(routes!(create_series_selection_batch))
        .routes(routes!(create_saved_view_batch))
        .routes(routes!(create_selection_batch))
        .routes(routes!(batch_status))
        .routes(routes!(list_batches))
        .routes(routes!(batch_apply))
}

// ───────── response shapes ─────────

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SearchStartedResp {
    pub run_id: Uuid,
    /// `true` when an in-flight run for the same target was reused
    /// instead of enqueueing a fresh one — UI can swallow the "Started
    /// fetching" toast in this case.
    pub coalesced: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema, Clone)]
pub struct CandidateView {
    pub source: String,
    pub external_id: String,
    pub bucket: String,
    pub score: f32,
    pub score_breakdown: serde_json::Value,
    pub candidate: serde_json::Value,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CandidatesResp {
    pub run_id: Uuid,
    pub status: String,
    pub providers: Vec<String>,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub items_total: i32,
    pub items_matched_high: i32,
    pub items_matched_medium: i32,
    pub items_matched_low: i32,
    /// Why the run failed. Admins get the job's error text; any other
    /// caller gets a fixed sentence whenever a failure was recorded.
    pub error_summary: Option<String>,
    pub candidates: Vec<CandidateView>,
    /// Match-outcome classification (matching-accuracy-1.0 M8).
    /// `None` while the run is still searching; populated once it
    /// completes. Drives the MetadataMatchDialog state — one-click
    /// apply on `SingleGoodMatch`, warning copy on `SingleBadCover`,
    /// flat list on `MultiGood` / `MultiBadCover`, empty state on
    /// `NoMatches`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub match_outcome: Option<MatchOutcomeView>,
    /// Provider-complete search: one entry per provider the run was
    /// started with — `answered` (with its candidate count), `quota`
    /// (owed; the run is parked and resumes it), `failed`, or `pending`.
    /// Empty on runs that predate the bookkeeping and on lookup runs.
    #[serde(default)]
    pub provider_status: Vec<crate::metadata::provider_status::ProviderStatus>,
    /// Live provider-quota snapshot + retry ETA (audit B13). Populated
    /// once the run finalizes so the dialog can show remaining budget
    /// before the next batch and a concrete "retries in …" while parked
    /// on quota; omitted while still `queued`/`searching`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub quota: Option<QuotaStateView>,
    /// What this run actually searched for (WP-2.8). Carries the
    /// effective query facts (so the dialog's "Adjust query" form can
    /// prefill from the run rather than re-resolving the entity) plus
    /// the run's provenance flags: `overridden` when the user supplied
    /// query overrides, `year_gate_relaxed` when the orchestrator fell
    /// back to the cover-aware year gate, `lookup` when the run came
    /// from a pasted provider URL / id. `None` only for legacy rows
    /// with no stored query.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub query: Option<SearchQueryView>,
}

/// Effective query + provenance flags for one run (WP-2.8). See
/// [`CandidatesResp::query`].
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SearchQueryView {
    /// `"series"` | `"issue"`.
    pub kind: String,
    /// Series name searched (the override when one was supplied).
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub year: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub publisher: Option<String>,
    /// Issue-scope only.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_number: Option<String>,
    /// Human label, e.g. `Saga` / `Saga #12`.
    pub label: String,
    pub overridden: bool,
    pub year_gate_relaxed: bool,
    pub lookup: bool,
}

impl SearchQueryView {
    fn from_stored(query: &Option<serde_json::Value>) -> Option<Self> {
        let q = query.as_ref()?;
        let kind = q.get("kind")?.as_str()?.to_owned();
        let str_field = |k: &str| q.get(k).and_then(|v| v.as_str()).map(str::to_owned);
        let int_field = |k: &str| q.get(k).and_then(|v| v.as_i64()).map(|n| n as i32);
        let (name, year, issue_number) = match kind.as_str() {
            "series" => (str_field("name")?, int_field("year"), None),
            "issue" => (
                str_field("series_name")?,
                int_field("series_year"),
                str_field("issue_number"),
            ),
            _ => return None,
        };
        let label = label_from_query(query).unwrap_or_else(|| name.clone());
        let flag = |k: &str| {
            q.get(k)
                .map(|v| match v {
                    serde_json::Value::Bool(b) => *b,
                    serde_json::Value::Null => false,
                    serde_json::Value::Object(m) => !m.is_empty(),
                    _ => true,
                })
                .unwrap_or(false)
        };
        Some(Self {
            kind,
            name,
            year,
            publisher: str_field("publisher"),
            issue_number,
            label,
            overridden: flag("overrides"),
            year_gate_relaxed: flag("year_gate_relaxed"),
            lookup: flag("lookup"),
        })
    }
}

/// Per-provider remaining-quota view for the match dialog (audit B13).
/// Mirrors `crate::metadata::provider::QuotaSnapshot`; ComicVine carries
/// only the hour bucket, Metron carries both the minute (`remaining_hour`)
/// and day buckets.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ProviderQuotaView {
    /// `"comicvine"` | `"metron"` | `"gcd"`.
    pub provider: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_hour: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub remaining_day: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub seconds_until_reset: Option<u64>,
    /// Headline upstream budget (WP-2.9) — the dialog shows a
    /// "N of M requests left today" note when it drops under 20%.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub budget: Option<crate::metadata::budget::RequestBudget>,
}

/// Quota state attached to a finalized run (audit B13).
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct QuotaStateView {
    /// Each enabled + configured provider's live budget. Empty when no
    /// provider is configured (the search itself returns
    /// `metadata.no_providers` in that case).
    pub providers: Vec<ProviderQuotaView>,
    /// Seconds until a quota-parked run retries, derived server-side from
    /// `metadata_run.resume_after` (clamped at 0). Only set while `status`
    /// is `awaiting_quota`; relative so the client renders it without a
    /// clock-skew-prone `Date.now()`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub retry_after_seconds: Option<u64>,
}

/// Discriminated view of the matcher's outcome classification.
/// Vocabulary mirrors [`crate::metadata::match_outcome::MatchOutcomeKind`]:
/// `single_good`, `multi_good`, `single_bad_cover`, `multi_bad_cover`,
/// `no_match`.
///
/// `top_hamming` is the top candidate's cover-pHash Hamming distance
/// when a phash pair was available, else `null`. `matched_via_alternate`
/// tells the UI whether the top match came from a variant (drives the
/// "via alternate cover" badge).
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MatchOutcomeView {
    pub kind: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top_hamming: Option<u32>,
    pub matched_via_alternate: bool,
}

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct CandidatesQuery {
    /// Pin a specific run; defaults to the latest run for the
    /// scope/entity.
    pub run_id: Option<Uuid>,
}

/// Optional per-run query overrides for `POST …/metadata/search`
/// (WP-2.8). Each supplied field replaces the corresponding fact read
/// from the local series / issue row **for this run only** — the rows
/// themselves are never mutated. Absent body ⇒ every field `None` ⇒
/// the pre-existing behaviour.
#[derive(Debug, Default, Clone, Deserialize, Serialize, garde::Validate, utoipa::ToSchema)]
pub struct SearchOverrides {
    /// Series name to search instead of the local one.
    #[serde(default)]
    #[garde(inner(length(chars, min = 1, max = 200), custom(non_blank)))]
    pub name: Option<String>,
    /// Series start year. Supplying it also pins the hard year gate —
    /// the orchestrator won't relax to the cover-aware gate for a year
    /// the user asserted.
    #[serde(default)]
    #[garde(inner(range(min = 1900, max = 2100)))]
    pub year: Option<i32>,
    #[serde(default)]
    #[garde(inner(length(chars, min = 1, max = 200), custom(non_blank)))]
    pub publisher: Option<String>,
    /// Issue-scope only; ignored on a series search. Lets an issue with
    /// no parsed `number_raw` be searched at all.
    #[serde(default)]
    #[garde(inner(length(chars, min = 1, max = 32), custom(non_blank)))]
    pub issue_number: Option<String>,
}

impl SearchOverrides {
    fn is_empty(&self) -> bool {
        self.name.is_none()
            && self.year.is_none()
            && self.publisher.is_none()
            && self.issue_number.is_none()
    }

    /// Only the supplied fields, for the `overrides` note on
    /// `metadata_run.query`.
    fn as_note(&self) -> serde_json::Value {
        let mut m = serde_json::Map::new();
        if let Some(v) = &self.name {
            m.insert(
                "name".into(),
                serde_json::Value::String(v.trim().to_owned()),
            );
        }
        if let Some(v) = self.year {
            m.insert("year".into(), serde_json::Value::from(v));
        }
        if let Some(v) = &self.publisher {
            m.insert(
                "publisher".into(),
                serde_json::Value::String(v.trim().to_owned()),
            );
        }
        if let Some(v) = &self.issue_number {
            m.insert(
                "issue_number".into(),
                serde_json::Value::String(v.trim().to_owned()),
            );
        }
        serde_json::Value::Object(m)
    }

    fn apply_to_series(&self, facts: &mut SeriesQueryFacts) {
        if let Some(v) = &self.name {
            facts.name = v.trim().to_owned();
        }
        if let Some(v) = self.year {
            facts.year = Some(v);
        }
        if let Some(v) = &self.publisher {
            facts.publisher = Some(v.trim().to_owned());
        }
    }

    fn apply_to_issue(&self, facts: &mut IssueQueryFacts) {
        if let Some(v) = &self.name {
            facts.series_name = v.trim().to_owned();
        }
        if let Some(v) = self.year {
            facts.series_year = Some(v);
        }
        if let Some(v) = &self.publisher {
            facts.publisher = Some(v.trim().to_owned());
        }
        if let Some(v) = &self.issue_number {
            facts.issue_number = v.trim().to_owned();
        }
    }
}

fn non_blank(value: &str, _: &()) -> garde::Result {
    if value.trim().is_empty() {
        return Err(garde::Error::new("must not be blank"));
    }
    Ok(())
}

/// Body for `POST …/metadata/lookup` (WP-2.8). Either paste a provider
/// page / API URL, or name the provider + its native id explicitly. The
/// URL wins when both are present.
#[derive(Debug, Default, Clone, Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct LookupReq {
    /// ComicVine (`…/4050-<id>/`, `…/4000-<id>/`) or Metron
    /// (`metron.cloud/series/<id>/`, `…/api/issue/<id>/`) URL.
    #[serde(default)]
    #[garde(inner(length(chars, max = 2048)))]
    pub url: Option<String>,
    /// `comicvine` | `metron` | `gcd`.
    #[serde(default)]
    #[garde(inner(length(chars, max = 32)))]
    pub source: Option<String>,
    /// Provider-native numeric id (a `4050-` / `4000-` prefix is
    /// tolerated and stripped).
    #[serde(default)]
    #[garde(inner(length(chars, max = 64)))]
    pub external_id: Option<String>,
}

/// `POST …/metadata/lookup` response. The run is already `completed`
/// with a single HIGH candidate at ordinal 0, so the client polls
/// `…/metadata/candidates?run_id=` once and goes straight to preview.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LookupResp {
    pub run_id: Uuid,
    pub source: String,
    pub external_id: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ApplyRequest {
    /// The run row produced by `POST .../metadata/search`. Required so
    /// the apply job can read the chosen candidate back from
    /// `metadata_run_candidate` rather than re-fetching from the
    /// provider.
    pub run_id: Uuid,
    /// 0-based rank from the orchestrator (lower = higher score).
    pub ordinal: i32,
    /// `fill_missing` (default) only writes fields that are currently
    /// empty; `replace_all` overwrites non-user fields. User-set
    /// fields stay sacred regardless unless `override_user_edits=true`
    /// (admin-only).
    #[serde(default = "default_fill_missing")]
    pub mode: ApplyMode,
    /// Pull + write the cover image. Defaults to true.
    #[serde(default = "default_true")]
    pub apply_cover: bool,
    /// `never` / `when_missing` (default) / `always`. Only applies to
    /// the primary cover; variants are always additive.
    #[serde(default = "default_when_missing")]
    pub cover_overwrite_policy: ApplyCoverPolicy,
    /// Bypass the user-precedence rule. Admin-only; non-admin callers
    /// get 403 if they request it.
    #[serde(default)]
    pub override_user_edits: bool,
    /// M5 preview-pane opt-in: when present, only the named fields
    /// (by `MetadataField::key()`) are applied; everything else is
    /// skipped. When absent, the legacy "apply every eligible field"
    /// behaviour applies (preserves backward compat for older
    /// clients).
    #[serde(default)]
    pub selected_fields: Option<Vec<String>>,
    /// M5 conflict-resolution: per-source list of external-ID rows
    /// where the user has opted to "Use theirs". The candidate's
    /// value replaces the user-set row for these sources. Other
    /// conflicts stay sacred.
    #[serde(default)]
    pub override_external_id_sources: Vec<String>,
}

impl OverridesUserEdits for ApplyRequest {
    fn override_user_edits(&self) -> bool {
        self.override_user_edits || !self.override_external_id_sources.is_empty()
    }
}

fn default_fill_missing() -> ApplyMode {
    ApplyMode::FillMissing
}
fn default_true() -> bool {
    true
}
fn default_when_missing() -> ApplyCoverPolicy {
    ApplyCoverPolicy::WhenMissing
}

#[derive(Copy, Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum ApplyCoverPolicy {
    Never,
    WhenMissing,
    Always,
}

impl From<ApplyCoverPolicy> for crate::jobs::metadata_apply::CoverPolicy {
    fn from(p: ApplyCoverPolicy) -> Self {
        match p {
            ApplyCoverPolicy::Never => crate::jobs::metadata_apply::CoverPolicy::Never,
            ApplyCoverPolicy::WhenMissing => crate::jobs::metadata_apply::CoverPolicy::WhenMissing,
            ApplyCoverPolicy::Always => crate::jobs::metadata_apply::CoverPolicy::Always,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ApplyAcceptedResp {
    pub run_id: Uuid,
    pub ordinal: i32,
    /// The series the apply targets (the issue's parent for an issue
    /// apply). With `issue_id`, lets the client match the completion
    /// event for *this* apply — `metadata.applied` / `metadata.failed`
    /// carry `run_id`, the writeback rescan's `scan.completed` carries
    /// the scoped `series_id` / `issue_id` (post-audit T1.6).
    pub series_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_id: Option<String>,
    /// `queued` — the apply job is in flight; the candidate row's
    /// `applied_at` flips once it completes. The Runs / Review-Queue
    /// surfaces (M6) reflect the new state via the same polling
    /// endpoint.
    pub status: String,
}

// ───────── /series/{slug}/metadata/search ─────────

#[utoipa::path(
    operation_id = "metadata_search_series",    post,
    path = "/series/{slug}/metadata/search",
    params(("slug" = String, Path)),
    request_body(content = Option<SearchOverrides>, description = "Optional query overrides (WP-2.8); omit the body for the local facts"),
    responses(
        (status = 202, body = SearchStartedResp),
        (status = 400, description = "no providers configured"),
        (status = 404, description = "series not found"),
        (status = 422, description = "override validation failed"),
        (status = 502, description = "queue error"),
    )
)]
#[handler]
pub async fn search_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Extension(_ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    OptionalValidated(overrides): OptionalValidated<SearchOverrides>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if !crate::library::access::series_page_visible(&app, &user, &s).await {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }

    let mut facts = SeriesQueryFacts {
        name: s.name.clone(),
        year: s.year,
        publisher: s.publisher.clone(),
        volume: s.volume,
        format: s.series_type.clone(),
    };
    // WP-2.8: overrides replace the local facts for this run only.
    overrides.apply_to_series(&mut facts);
    let year_asserted = overrides.year.is_some();

    let providers = orchestrator::build_providers(&app.cfg(), app.jobs.redis.clone());
    if providers.is_empty() {
        return error(
            StatusCode::BAD_REQUEST,
            "metadata.no_providers",
            "no metadata providers are configured + enabled",
        );
    }
    let providers_listed: Vec<_> = providers.iter().map(|p| p.id()).collect();

    // Start a run row first so we have an id to reserve the slot
    // against. If the slot was already taken, roll back the run row
    // and surface the coalesced id.
    let new_run_id = match orchestrator::start_run(
        &app.db,
        orchestrator::StartRunArgs {
            scope: orchestrator::scope::SERIES,
            scope_entity_id: Some(s.id.to_string()),
            library_id: Some(s.library_id),
            triggered_by: Some(user.id),
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &providers_listed,
            query: metadata_search::series_stored_query(&facts),
            batch_id: None,
        },
    )
    .await
    {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, "metadata_search: start_run failed");
            return error(
                StatusCode::BAD_GATEWAY,
                "metadata.queue",
                "run insert failed",
            );
        }
    };

    if !overrides.is_empty() {
        note_overrides(&app, new_run_id, &overrides).await;
    }

    let winner_run_id = match metadata_search::reserve_series_slot(&app, s.id, new_run_id).await {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, "metadata_search: slot reservation failed");
            return error(StatusCode::BAD_GATEWAY, "metadata.queue", "redis error");
        }
    };

    if winner_run_id != new_run_id {
        // Existing run already in flight — discard the speculative
        // row we just inserted.
        let _ = metadata_run::Entity::delete_by_id(new_run_id)
            .exec(&app.db)
            .await;
        return (
            StatusCode::ACCEPTED,
            Json(SearchStartedResp {
                run_id: winner_run_id,
                coalesced: true,
            }),
        )
            .into_response();
    }

    use apalis::prelude::TaskSink;
    let mut storage = app.jobs.metadata_search_series_storage.clone();
    if let Err(e) = storage
        .push(metadata_search::SearchSeriesJob {
            run_id: new_run_id,
            series_id: s.id,
            library_id: Some(s.library_id),
            facts,
            year_asserted,
        })
        .await
    {
        tracing::error!(error = %e, "metadata_search: push to queue failed");
        let _ = orchestrator::fail_run(&app.db, new_run_id, "queue push failed").await;
        return error(
            StatusCode::BAD_GATEWAY,
            "metadata.queue",
            "queue push failed",
        );
    }

    (
        StatusCode::ACCEPTED,
        Json(SearchStartedResp {
            run_id: new_run_id,
            coalesced: false,
        }),
    )
        .into_response()
}

// ───────── /series/{slug}/metadata/candidates ─────────

#[utoipa::path(
    operation_id = "metadata_candidates_series",    get,
    path = "/series/{slug}/metadata/candidates",
    params(("slug" = String, Path), CandidatesQuery),
    responses(
        (status = 200, body = CandidatesResp),
        (status = 404, description = "series not found / no run"),
    )
)]
#[handler]
pub async fn candidates_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Path(slug): Path<String>,
    Query(q): Query<CandidatesQuery>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if !crate::library::access::series_page_visible(&app, &user, &s).await {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }

    let run = match q.run_id {
        Some(id) => match orchestrator::fetch_run(&app.db, id).await {
            Ok(Some(r)) => r,
            Ok(None) => {
                return error(
                    StatusCode::NOT_FOUND,
                    "metadata.run_not_found",
                    "no such run",
                );
            }
            Err(e) => {
                tracing::error!(error = %e, "metadata_search: fetch_run failed");
                return error(StatusCode::BAD_GATEWAY, "internal", "internal");
            }
        },
        None => {
            match latest_run_for_scope(&app, orchestrator::scope::SERIES, &s.id.to_string()).await {
                Some(r) => r,
                None => {
                    return error(
                        StatusCode::NOT_FOUND,
                        "metadata.run_not_found",
                        "no run yet for this series",
                    );
                }
            }
        }
    };

    // Guard cross-entity poking via ?run_id= — only return runs that
    // belong to *this* series.
    if run.scope != orchestrator::scope::SERIES
        || run.scope_entity_id.as_deref() != Some(s.id.to_string().as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    }
    Json(build_candidates_resp(&app, &user, run).await).into_response()
}

// ───────── /series/{slug}/metadata/coverage-hints ─────────

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct CoverageHintsQuery {
    /// The series search run whose candidates to check.
    pub run_id: Uuid,
    /// Comma-separated candidate ordinals, at most
    /// [`coverage::HINT_MAX_PER_REQUEST`] (the dialog asks for the top
    /// three, others when the user expands one).
    pub ordinals: String,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CoverageHintsResp {
    /// One per requested ordinal, in request order.
    pub hints: Vec<CoverageHintView>,
    /// Ordinals one request may ask for.
    pub max_per_request: u32,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CoverageHintView {
    pub ordinal: i32,
    #[serde(flatten)]
    pub hint: coverage::SeriesCoverageHint,
}

/// How well each series candidate covers the local issues (number +
/// cover date), e.g. "covers 119 of 134 · #500–512 not in this series".
/// **Display only** — scores, buckets and ranking are untouched. Each hint
/// needs the candidate's issue list (cached 24 h); uncached lists are
/// bounded per series and provider by the coverage request budget per
/// hour and by a 30 s wall clock, and come back `not_computed` with a
/// reason when skipped.
#[utoipa::path(
    operation_id = "metadata_coverage_hints_series", get,
    path = "/series/{slug}/metadata/coverage-hints",
    params(("slug" = String, Path), CoverageHintsQuery),
    responses(
        (status = 200, body = CoverageHintsResp),
        (status = 404, description = "series / run / candidate not found"),
        (status = 422, description = "no ordinals, malformed, or more than the per-request cap"),
    )
)]
#[handler]
pub async fn coverage_hints_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Path(slug): Path<String>,
    Query(q): Query<CoverageHintsQuery>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    let acl = crate::library::access::for_library(&app, &user, s.library_id).await;
    if !crate::library::access::series_page_ok(&acl, &user, &s) {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }
    let mut ordinals: Vec<i32> = Vec::new();
    for part in q
        .ordinals
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
    {
        let Ok(n) = part.parse::<i32>() else {
            return error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation",
                "ordinals must be comma-separated integers",
            );
        };
        if !ordinals.contains(&n) {
            ordinals.push(n);
        }
    }
    if ordinals.is_empty() || ordinals.len() > coverage::HINT_MAX_PER_REQUEST {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            &format!(
                "ask for 1–{} candidates per request",
                coverage::HINT_MAX_PER_REQUEST
            ),
        );
    }
    let run = match orchestrator::fetch_run(&app.db, q.run_id).await {
        Ok(Some(r)) => r,
        Ok(None) => {
            return error(
                StatusCode::NOT_FOUND,
                "metadata.run_not_found",
                "no such run",
            );
        }
        Err(e) => {
            tracing::error!(error = %e, "coverage hints: fetch_run failed");
            return error(StatusCode::BAD_GATEWAY, "internal", "internal");
        }
    };
    if run.scope != orchestrator::scope::SERIES
        || run.scope_entity_id.as_deref() != Some(s.id.to_string().as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    }
    let mut rows = Vec::with_capacity(ordinals.len());
    for o in &ordinals {
        match entity::metadata_run_candidate::Entity::find_by_id((run.id, *o))
            .one(&app.db)
            .await
        {
            Ok(Some(r)) => rows.push(r),
            Ok(None) => {
                return error(
                    StatusCode::NOT_FOUND,
                    "metadata.candidate_not_found",
                    "no candidate with that ordinal",
                );
            }
            Err(e) => {
                tracing::error!(error = %e, "coverage hints: candidate lookup failed");
                return error(StatusCode::BAD_GATEWAY, "internal", "internal");
            }
        }
    }
    // The reader's own view of the run: an issue above their cap is never
    // counted or named as missing (WP-2.7).
    let local = match coverage::load_local_for(&app.db, s.id, &acl).await {
        Ok(l) => l,
        Err(e) => {
            tracing::error!(error = %e, "coverage hints: load local issues failed");
            return error(StatusCode::BAD_GATEWAY, "internal", "internal");
        }
    };
    let deadline = std::time::Instant::now() + coverage::HINT_TIME_BUDGET;
    let mut hints = Vec::with_capacity(rows.len());
    for row in rows {
        let hint = match crate::metadata::apply::parse_source(&row.source)
            .and_then(|src| crate::metadata::apply::build_provider(&app, src))
        {
            Some(provider) => {
                coverage::series_hint(
                    &app.jobs.redis,
                    &*provider,
                    s.id,
                    &local,
                    &row.external_id,
                    deadline,
                )
                .await
            }
            None => coverage::SeriesCoverageHint::not_computed(
                &row.source,
                &row.external_id,
                coverage::HintSkipReason::NotConfigured,
            ),
        };
        hints.push(CoverageHintView {
            ordinal: row.ordinal,
            hint,
        });
    }
    Json(CoverageHintsResp {
        hints,
        max_per_request: coverage::HINT_MAX_PER_REQUEST as u32,
    })
    .into_response()
}

// ───────── /series/{slug}/metadata/pause + resume + status ─────────

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SyncStatusResp {
    pub series_slug: String,
    pub paused: bool,
    pub last_metadata_sync_at: Option<String>,
    /// `external_ids` row count for this series (UI uses it to render
    /// "matched against 2 sources" without a second round-trip).
    pub linked_source_count: i64,
}

#[utoipa::path(
    operation_id = "metadata_sync_status_series",    get,
    path = "/series/{slug}/metadata/status",
    params(("slug" = String, Path)),
    responses(
        (status = 200, body = SyncStatusResp),
        (status = 404, description = "series not found"),
    )
)]
#[handler]
pub async fn sync_status_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Path(slug): Path<String>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if !crate::library::access::series_page_visible(&app, &user, &s).await {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }
    let linked = entity::external_id::Entity::find()
        .filter(entity::external_id::Column::EntityType.eq("series"))
        .filter(entity::external_id::Column::EntityId.eq(s.id.to_string()))
        .count(&app.db)
        .await
        .unwrap_or(0) as i64;
    Json(SyncStatusResp {
        series_slug: s.slug.clone(),
        paused: s.metadata_sync_paused,
        last_metadata_sync_at: s.last_metadata_sync_at.map(|t| t.to_rfc3339()),
        linked_source_count: linked,
    })
    .into_response()
}

#[utoipa::path(
    operation_id = "metadata_pause_series",    post,
    path = "/series/{slug}/metadata/pause",
    params(("slug" = String, Path)),
    responses(
        (status = 200, body = SyncStatusResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "series not found"),
    )
)]
#[handler]
pub async fn pause_series(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
) -> Response {
    let (resp, entry) = match toggle_metadata_sync_paused(&app, &user, &ctx, &slug, true).await {
        Ok(done) => done,
        Err(resp) => return resp,
    };
    crate::audit::record(&app.db, entry).await;
    resp
}

#[utoipa::path(
    operation_id = "metadata_resume_series",    post,
    path = "/series/{slug}/metadata/resume",
    params(("slug" = String, Path)),
    responses(
        (status = 200, body = SyncStatusResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "series not found"),
    )
)]
#[handler]
pub async fn resume_series(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
) -> Response {
    let (resp, entry) = match toggle_metadata_sync_paused(&app, &user, &ctx, &slug, false).await {
        Ok(done) => done,
        Err(resp) => return resp,
    };
    crate::audit::record(&app.db, entry).await;
    resp
}

/// Most series one bulk pause/resume may name.
pub const SYNC_SELECTION_MAX_SERIES: usize = 100;

/// `POST /metadata/sync/selection` request.
#[derive(Debug, Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct SyncSelectionReq {
    #[garde(length(min = 1, max = SYNC_SELECTION_MAX_SERIES))]
    pub series_ids: Vec<Uuid>,
    /// `true` pauses metadata sync, `false` resumes it.
    #[garde(skip)]
    pub paused: bool,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SyncSelectionResp {
    /// Series whose flag changed.
    pub updated: usize,
    /// Series already in the requested state.
    pub unchanged: usize,
    /// Unknown or removed series.
    pub not_found: usize,
}

/// `POST /metadata/sync/selection` — pause or resume metadata sync for every
/// selected series (the multi-select "Pause / Resume metadata sync"): a
/// paused series is skipped by the weekly refresh and the automatic
/// searches, same as the series Metadata tab's toggle. One `UPDATE`, one
/// audit row.
#[utoipa::path(
    operation_id = "metadata_sync_selection",    post,
    path = "/metadata/sync/selection",
    request_body = SyncSelectionReq,
    responses(
        (status = 200, body = SyncSelectionResp),
        (status = 403, description = "admin only"),
        (status = 422, description = "empty selection, or over the cap"),
    )
)]
#[handler]
pub async fn sync_selection(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Validated(req): Validated<SyncSelectionReq>,
) -> Response {
    let targets = match resolve_selected_series(&app.db, &req.series_ids).await {
        Ok(t) => t,
        Err(e) => {
            tracing::error!(error = %e, "sync selection: series lookup failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    let distinct: std::collections::HashSet<Uuid> = req.series_ids.iter().copied().collect();
    let ids: Vec<Uuid> = targets.iter().map(|(id, _)| *id).collect();
    let updated = if ids.is_empty() {
        0
    } else {
        match series::Entity::update_many()
            .col_expr(
                series::Column::MetadataSyncPaused,
                sea_orm::sea_query::Expr::value(req.paused),
            )
            .col_expr(
                series::Column::UpdatedAt,
                sea_orm::sea_query::Expr::value(chrono::Utc::now().fixed_offset()),
            )
            .filter(series::Column::Id.is_in(ids.iter().copied()))
            .filter(series::Column::MetadataSyncPaused.ne(req.paused))
            .exec(&app.db)
            .await
        {
            Ok(r) => r.rows_affected as usize,
            Err(e) => {
                tracing::error!(error = %e, "sync selection: update failed");
                return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
            }
        }
    };
    let resp = SyncSelectionResp {
        updated,
        unchanged: ids.len() - updated,
        not_found: distinct.len() - ids.len(),
    };
    crate::audit::record(
        &app.db,
        crate::audit::AuditEntry {
            actor_id: user.id,
            action: if req.paused {
                "admin.series.metadata_pause_selection"
            } else {
                "admin.series.metadata_resume_selection"
            },
            target_type: None,
            target_id: None,
            payload: serde_json::json!({
                "series_ids": ids.iter().map(Uuid::to_string).collect::<Vec<_>>(),
                "updated": resp.updated,
                "unchanged": resp.unchanged,
                "not_found": resp.not_found,
            }),
            ip: ctx.ip_string(),
            user_agent: ctx.user_agent.clone(),
        },
    )
    .await;
    Json(resp).into_response()
}

/// Flip `series.metadata_sync_paused`. Returns the response plus the audit
/// row for the caller to record — the admin-gated handlers write it in
/// their own bodies so `audit-check` sees it.
async fn toggle_metadata_sync_paused(
    app: &AppState,
    user: &CurrentUser,
    ctx: &RequestContext,
    slug: &str,
    paused: bool,
) -> Result<(Response, crate::audit::AuditEntry<'static>), Response> {
    let s = crate::api::series::find_by_slug(&app.db, slug).await?;
    let was = s.metadata_sync_paused;
    let mut am: entity::series::ActiveModel = s.clone().into();
    am.metadata_sync_paused = sea_orm::Set(paused);
    am.updated_at = sea_orm::Set(chrono::Utc::now().fixed_offset());
    if let Err(e) = am.update(&app.db).await {
        tracing::error!(error = %e, "metadata pause/resume update failed");
        return Err(error(StatusCode::BAD_GATEWAY, "internal", "internal"));
    }
    let action: &'static str = if paused {
        "admin.series.metadata_pause"
    } else {
        "admin.series.metadata_resume"
    };
    let entry = crate::audit::AuditEntry {
        actor_id: user.id,
        action,
        target_type: Some("series"),
        target_id: Some(s.id.to_string()),
        payload: serde_json::json!({ "was": was, "now": paused }),
        ip: ctx.ip_string(),
        user_agent: ctx.user_agent.clone(),
    };
    let linked = entity::external_id::Entity::find()
        .filter(entity::external_id::Column::EntityType.eq("series"))
        .filter(entity::external_id::Column::EntityId.eq(s.id.to_string()))
        .count(&app.db)
        .await
        .unwrap_or(0) as i64;
    let resp = Json(SyncStatusResp {
        series_slug: s.slug.clone(),
        paused,
        last_metadata_sync_at: s.last_metadata_sync_at.map(|t| t.to_rfc3339()),
        linked_source_count: linked,
    })
    .into_response();
    Ok((resp, entry))
}

// ───────── per-issue ─────────

#[utoipa::path(
    operation_id = "metadata_search_issue",    post,
    path = "/series/{slug}/issues/{issue_slug}/metadata/search",
    params(("slug" = String, Path), ("issue_slug" = String, Path)),
    request_body(content = Option<SearchOverrides>, description = "Optional query overrides (WP-2.8); omit the body for the local facts"),
    responses(
        (status = 202, body = SearchStartedResp),
        (status = 400, description = "no providers configured"),
        (status = 404, description = "issue not found"),
        (status = 422, description = "override validation failed"),
        (status = 502, description = "queue error"),
    )
)]
#[handler]
pub async fn search_issue(
    State(app): State<AppState>,
    user: CurrentUser,
    Extension(_ctx): Extension<RequestContext>,
    Path((slug, issue_slug)): Path<(String, String)>,
    OptionalValidated(overrides): OptionalValidated<SearchOverrides>,
) -> Response {
    let (s, i) = match visible_series_issue(&app, &user, &slug, &issue_slug).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };

    // WP-2.8: an `issue_number` override makes an un-numbered issue
    // searchable; otherwise the local `number_raw` is required.
    let issue_number = match overrides
        .issue_number
        .as_deref()
        .map(str::trim)
        .filter(|n| !n.is_empty())
    {
        Some(n) => n.to_owned(),
        None => match i.number_raw.clone().filter(|s| !s.trim().is_empty()) {
            Some(n) => n,
            None => {
                return error(
                    StatusCode::BAD_REQUEST,
                    "metadata.no_issue_number",
                    "issue has no number_raw; supply an issue_number override to search",
                );
            }
        },
    };

    let mut facts = IssueQueryFacts {
        series_name: s.name.clone(),
        series_year: s.year,
        publisher: s.publisher.clone(),
        volume: s.volume,
        issue_number,
        issue_year: i.year,
        format: crate::metadata::matcher::local_issue_format_hint(
            crate::metadata::matcher::LocalIssueFormat {
                issue_format: i.format.as_deref(),
                special_type: i.special_type.as_deref(),
                series_type: s.series_type.as_deref(),
                manga: i.manga.as_deref(),
                series_name: &s.name,
                issue_number: i.number_raw.as_deref(),
            },
        ),
        special_type: i.special_type.clone(),
        archive_series_name: crate::metadata::sidecar_compose::special_series_name(&i, &s.name)
            .or_else(|| crate::metadata::sidecar_compose::archive_series_name(&i)),
        barcodes: crate::metadata::matcher::local_barcodes(&app.db, &i.id).await,
    };
    overrides.apply_to_issue(&mut facts);
    let year_asserted = overrides.year.is_some();
    let overrides_empty = overrides.is_empty();

    let providers = orchestrator::build_providers(&app.cfg(), app.jobs.redis.clone());
    if providers.is_empty() {
        return error(
            StatusCode::BAD_REQUEST,
            "metadata.no_providers",
            "no metadata providers are configured + enabled",
        );
    }
    let providers_listed: Vec<_> = providers.iter().map(|p| p.id()).collect();

    // Effective per-provider series target for this issue — folds any
    // covering `series_provider_range` mapping over the parent series'
    // `external_ids` default so a divergent issue narrows to the right
    // provider series. See `metadata::range_map`.
    let canonical_number = crate::metadata::matcher::canonical_issue_number(&facts.issue_number);
    let series_targets =
        crate::metadata::range_map::resolve_for_issue(&app.db, s.id, &canonical_number)
            .await
            .unwrap_or_default();

    let new_run_id = match orchestrator::start_run(
        &app.db,
        orchestrator::StartRunArgs {
            scope: orchestrator::scope::ISSUE,
            scope_entity_id: Some(i.id.clone()),
            library_id: Some(s.library_id),
            triggered_by: Some(user.id),
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &providers_listed,
            query: metadata_search::issue_stored_query(&facts),
            batch_id: None,
        },
    )
    .await
    {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, "metadata_search issue: start_run failed");
            return error(
                StatusCode::BAD_GATEWAY,
                "metadata.queue",
                "run insert failed",
            );
        }
    };

    if !overrides.is_empty() {
        note_overrides(&app, new_run_id, &overrides).await;
    }

    let winner_run_id = match metadata_search::reserve_issue_slot(&app, &i.id, new_run_id).await {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, "metadata_search issue: slot reservation failed");
            return error(StatusCode::BAD_GATEWAY, "metadata.queue", "redis error");
        }
    };
    if winner_run_id != new_run_id {
        let _ = metadata_run::Entity::delete_by_id(new_run_id)
            .exec(&app.db)
            .await;
        return (
            StatusCode::ACCEPTED,
            Json(SearchStartedResp {
                run_id: winner_run_id,
                coalesced: true,
            }),
        )
            .into_response();
    }

    use apalis::prelude::TaskSink;
    let mut storage = app.jobs.metadata_search_issue_storage.clone();
    if let Err(e) = storage
        .push(metadata_search::SearchIssueJob {
            run_id: new_run_id,
            issue_id: i.id.clone(),
            library_id: Some(s.library_id),
            facts,
            series_targets,
            year_asserted,
            // The dialog search shows alternatives; only batch children
            // answer covered issues by direct lookup. The coverage-assigned
            // issue is *added* per provider (compare mode defaults to it)
            // unless the user overrode the query — then they're searching
            // for something else.
            direct_lookup: false,
            coverage_candidates: overrides_empty,
            direct_only: None,
        })
        .await
    {
        tracing::error!(error = %e, "metadata_search issue: push failed");
        let _ = orchestrator::fail_run(&app.db, new_run_id, "queue push failed").await;
        return error(
            StatusCode::BAD_GATEWAY,
            "metadata.queue",
            "queue push failed",
        );
    }

    (
        StatusCode::ACCEPTED,
        Json(SearchStartedResp {
            run_id: new_run_id,
            coalesced: false,
        }),
    )
        .into_response()
}

// ───────── lookup by provider URL / id (WP-2.8) ─────────

#[utoipa::path(
    operation_id = "metadata_lookup_series",    post,
    path = "/series/{slug}/metadata/lookup",
    params(("slug" = String, Path)),
    request_body = LookupReq,
    responses(
        (status = 200, body = LookupResp),
        (status = 404, description = "series not found / provider has no such record"),
        (status = 422, description = "bad URL / id, or provider not configured"),
        (status = 502, description = "provider error"),
        (status = 503, description = "provider quota exhausted"),
    )
)]
#[handler]
pub async fn lookup_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Extension(_ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    Validated(req): Validated<LookupReq>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if !crate::library::access::series_page_visible(&app, &user, &s).await {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }
    let facts = SeriesQueryFacts {
        name: s.name.clone(),
        year: s.year,
        publisher: s.publisher.clone(),
        volume: s.volume,
        format: s.series_type.clone(),
    };
    run_lookup(
        &app,
        &user,
        LookupEntity::Series,
        &req,
        LookupTarget {
            scope: orchestrator::scope::SERIES,
            scope_entity_id: s.id.to_string(),
            library_id: s.library_id,
            query: metadata_search::series_stored_query(&facts),
        },
    )
    .await
}

#[utoipa::path(
    operation_id = "metadata_lookup_issue",    post,
    path = "/series/{slug}/issues/{issue_slug}/metadata/lookup",
    params(("slug" = String, Path), ("issue_slug" = String, Path)),
    request_body = LookupReq,
    responses(
        (status = 200, body = LookupResp),
        (status = 404, description = "issue not found / provider has no such record"),
        (status = 422, description = "bad URL / id, or provider not configured"),
        (status = 502, description = "provider error"),
        (status = 503, description = "provider quota exhausted"),
    )
)]
#[handler]
pub async fn lookup_issue(
    State(app): State<AppState>,
    user: CurrentUser,
    Extension(_ctx): Extension<RequestContext>,
    Path((slug, issue_slug)): Path<(String, String)>,
    Validated(req): Validated<LookupReq>,
) -> Response {
    let (s, i) = match visible_series_issue(&app, &user, &slug, &issue_slug).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };
    let facts = IssueQueryFacts {
        series_name: s.name.clone(),
        series_year: s.year,
        publisher: s.publisher.clone(),
        volume: s.volume,
        issue_number: i.number_raw.clone().unwrap_or_default(),
        issue_year: i.year,
        format: crate::metadata::matcher::local_issue_format_hint(
            crate::metadata::matcher::LocalIssueFormat {
                issue_format: i.format.as_deref(),
                special_type: i.special_type.as_deref(),
                series_type: s.series_type.as_deref(),
                manga: i.manga.as_deref(),
                series_name: &s.name,
                issue_number: i.number_raw.as_deref(),
            },
        ),
        special_type: i.special_type.clone(),
        archive_series_name: crate::metadata::sidecar_compose::special_series_name(&i, &s.name)
            .or_else(|| crate::metadata::sidecar_compose::archive_series_name(&i)),
        barcodes: Vec::new(),
    };
    run_lookup(
        &app,
        &user,
        LookupEntity::Issue,
        &req,
        LookupTarget {
            scope: orchestrator::scope::ISSUE,
            scope_entity_id: i.id.clone(),
            library_id: s.library_id,
            query: metadata_search::issue_stored_query(&facts),
        },
    )
    .await
}

/// The local entity a lookup run is recorded against.
struct LookupTarget {
    scope: &'static str,
    scope_entity_id: String,
    library_id: Uuid,
    query: orchestrator::StoredQuery,
}

/// Shared body of [`lookup_series`] / [`lookup_issue`]: resolve the
/// request into a provider ref, fetch the detail record through the
/// provider's cache + rate bucket, and persist a completed run holding
/// that one record as a HIGH candidate. Rejections are 422 with the
/// field named in `error.details` so the dialog binds them inline.
async fn run_lookup(
    app: &AppState,
    user: &CurrentUser,
    entity: LookupEntity,
    req: &LookupReq,
    target: LookupTarget,
) -> Response {
    let provider_ref = match lookup::resolve(
        entity,
        req.url.as_deref(),
        req.source.as_deref(),
        req.external_id.as_deref(),
    ) {
        Ok(r) => r,
        Err(e) => {
            return crate::api::respond_with_field_errors(
                StatusCode::UNPROCESSABLE_ENTITY,
                shared::error::ApiErrorCode::Validation,
                e.to_string(),
                vec![shared::error::FieldError {
                    field: e.field().to_owned(),
                    message: e.to_string(),
                }],
            );
        }
    };
    let Some(provider) = apply::build_provider(app, provider_ref.source) else {
        let msg = format!(
            "{} is not configured + enabled; add credentials under Admin → Metadata → Providers",
            provider_ref.source.as_str()
        );
        return crate::api::respond_with_field_errors(
            StatusCode::UNPROCESSABLE_ENTITY,
            shared::error::ApiErrorCode::Validation,
            msg.clone(),
            vec![shared::error::FieldError {
                field: if req.url.as_deref().is_some_and(|u| !u.trim().is_empty()) {
                    "url".into()
                } else {
                    "source".into()
                },
                message: msg,
            }],
        );
    };

    let detail = match entity {
        LookupEntity::Series => {
            apply::fetch_series_detail(app, &*provider, &provider_ref.external_id).await
        }
        LookupEntity::Issue => {
            apply::fetch_issue_detail(app, &*provider, &provider_ref.external_id).await
        }
    };
    let detail = match detail {
        Ok(d) => d,
        Err(crate::metadata::ProviderError::NotFound(_)) => {
            return error(
                StatusCode::NOT_FOUND,
                "metadata.lookup_not_found",
                &format!(
                    "{} has no {} with id {}",
                    provider_ref.source.as_str(),
                    entity.as_str(),
                    provider_ref.external_id
                ),
            );
        }
        Err(crate::metadata::ProviderError::QuotaExceeded { retry_after_secs }) => {
            return error(
                StatusCode::SERVICE_UNAVAILABLE,
                "metadata.quota_exhausted",
                &format!(
                    "{} is out of quota; retry in {retry_after_secs}s",
                    provider_ref.source.as_str()
                ),
            );
        }
        Err(e) => {
            tracing::warn!(
                source = provider_ref.source.as_str(),
                external_id = %provider_ref.external_id,
                error = %e,
                "metadata lookup: provider fetch failed"
            );
            return error(
                StatusCode::BAD_GATEWAY,
                "metadata.provider_error",
                &format!("{} lookup failed: {e}", provider_ref.source.as_str()),
            );
        }
    };

    let payload = match entity {
        LookupEntity::Series => {
            orchestrator::CandidatePayload::Series(lookup::series_candidate_from_detail(
                provider_ref.source,
                &provider_ref.external_id,
                &detail,
            ))
        }
        LookupEntity::Issue => {
            orchestrator::CandidatePayload::Issue(lookup::issue_candidate_from_detail(
                provider_ref.source,
                &provider_ref.external_id,
                &detail,
            ))
        }
    };
    let candidate = orchestrator::RankedCandidate {
        source: provider_ref.source,
        external_id: provider_ref.external_id.clone(),
        // A user-pointed record is by definition the match: full text
        // score, no cover Hamming (none was compared).
        score: crate::metadata::matcher::Score {
            total: 100.0,
            name: 100.0,
            year: 100.0,
            publisher: 100.0,
            issue_number: 100.0,
            volume: 0.0,
            cover_hamming: None,
            matched_via_alternate: false,
            format: 0.0,
            format_mismatch: false,
            parent_run_collision: false,
        },
        bucket: crate::metadata::matcher::Confidence::High,
        payload,
        coverage: None,
    };

    let providers_listed = [provider_ref.source];
    let run_id = match orchestrator::start_run(
        &app.db,
        orchestrator::StartRunArgs {
            scope: target.scope,
            scope_entity_id: Some(target.scope_entity_id),
            library_id: Some(target.library_id),
            triggered_by: Some(user.id),
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &providers_listed,
            query: target.query,
            batch_id: None,
        },
    )
    .await
    {
        Ok(id) => id,
        Err(e) => {
            tracing::error!(error = %e, "metadata lookup: start_run failed");
            return error(
                StatusCode::BAD_GATEWAY,
                "metadata.queue",
                "run insert failed",
            );
        }
    };
    let mut note = serde_json::json!({
        "source": provider_ref.source.as_str(),
        "external_id": provider_ref.external_id,
    });
    if let Some(u) = req.url.as_deref().map(str::trim).filter(|u| !u.is_empty()) {
        note["url"] = serde_json::Value::String(u.to_owned());
    }
    if let Err(e) =
        orchestrator::annotate_query(&app.db, run_id, serde_json::json!({ "lookup": note })).await
    {
        tracing::warn!(run_id = %run_id, error = %e, "metadata lookup: annotation failed");
    }
    if let Err(e) = orchestrator::finalize_lookup_run(&app.db, run_id, &candidate).await {
        tracing::error!(error = %e, "metadata lookup: finalize failed");
        let _ = orchestrator::fail_run(&app.db, run_id, "lookup finalize failed").await;
        return error(
            StatusCode::BAD_GATEWAY,
            "metadata.queue",
            "run finalize failed",
        );
    }

    Json(LookupResp {
        run_id,
        source: provider_ref.source.as_str().to_owned(),
        external_id: provider_ref.external_id,
    })
    .into_response()
}

/// Record the user's query overrides on the run (WP-2.8). Soft-fails:
/// the note is advisory, the job payload already carries the effective
/// facts.
async fn note_overrides(app: &AppState, run_id: Uuid, overrides: &SearchOverrides) {
    if let Err(e) = orchestrator::annotate_query(
        &app.db,
        run_id,
        serde_json::json!({ "overrides": overrides.as_note() }),
    )
    .await
    {
        tracing::warn!(run_id = %run_id, error = %e, "metadata_search: overrides annotation failed");
    }
}

#[utoipa::path(
    operation_id = "metadata_candidates_issue",    get,
    path = "/series/{slug}/issues/{issue_slug}/metadata/candidates",
    params(("slug" = String, Path), ("issue_slug" = String, Path), CandidatesQuery),
    responses(
        (status = 200, body = CandidatesResp),
        (status = 404, description = "issue / run not found"),
    )
)]
#[handler]
pub async fn candidates_issue(
    State(app): State<AppState>,
    user: CurrentUser,
    Path((slug, issue_slug)): Path<(String, String)>,
    Query(q): Query<CandidatesQuery>,
) -> Response {
    let (_, i) = match visible_series_issue(&app, &user, &slug, &issue_slug).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };
    let run = match q.run_id {
        Some(id) => match orchestrator::fetch_run(&app.db, id).await {
            Ok(Some(r)) => r,
            Ok(None) => {
                return error(
                    StatusCode::NOT_FOUND,
                    "metadata.run_not_found",
                    "no such run",
                );
            }
            Err(e) => {
                tracing::error!(error = %e, "metadata_search issue: fetch_run failed");
                return error(StatusCode::BAD_GATEWAY, "internal", "internal");
            }
        },
        None => match latest_run_for_scope(&app, orchestrator::scope::ISSUE, &i.id).await {
            Some(r) => r,
            None => {
                return error(
                    StatusCode::NOT_FOUND,
                    "metadata.run_not_found",
                    "no run yet for this issue",
                );
            }
        },
    };
    if run.scope != orchestrator::scope::ISSUE
        || run.scope_entity_id.as_deref() != Some(i.id.as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    }
    Json(build_candidates_resp(&app, &user, run).await).into_response()
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct AcceptMetadataResp {
    /// RFC3339 time the issue is marked "metadata complete", or `null` after
    /// un-accepting. The issue's completeness tier reads `accepted` while set.
    pub metadata_review_accepted_at: Option<String>,
}

/// Set / clear the "mark metadata complete" acknowledgement on an issue (B4).
/// This never touches field data — it only records the operator's judgement,
/// so the completeness overlay reports `accepted` instead of `needs_metadata`
/// (the detail view still lists the real gaps). Returns the response plus
/// the audit row for the admin-gated caller to record in its own body.
async fn set_issue_metadata_accepted(
    app: &AppState,
    user: &CurrentUser,
    ctx: &RequestContext,
    slug: &str,
    issue_slug: &str,
    accept: bool,
) -> Result<(Response, crate::audit::AuditEntry<'static>), Response> {
    let Some((_, i)) = find_series_issue(app, slug, issue_slug).await else {
        return Err(error(
            StatusCode::NOT_FOUND,
            "issue.not_found",
            "issue not found",
        ));
    };
    let now = chrono::Utc::now().fixed_offset();
    let accepted_at = accept.then_some(now);
    let mut am: issue::ActiveModel = i.clone().into();
    am.metadata_review_accepted_at = sea_orm::Set(accepted_at);
    am.metadata_review_accepted_by = sea_orm::Set(accept.then_some(user.id));
    am.updated_at = sea_orm::Set(now);
    if let Err(e) = am.update(&app.db).await {
        tracing::error!(error = %e, "issue metadata accept update failed");
        return Err(error(StatusCode::BAD_GATEWAY, "internal", "internal"));
    }
    let entry = crate::audit::AuditEntry {
        actor_id: user.id,
        action: if accept {
            "metadata.issue.accept"
        } else {
            "metadata.issue.unaccept"
        },
        target_type: Some("issue"),
        target_id: Some(i.id.clone()),
        payload: serde_json::json!({ "accepted": accept }),
        ip: ctx.ip_string(),
        user_agent: ctx.user_agent.clone(),
    };
    let resp = Json(AcceptMetadataResp {
        metadata_review_accepted_at: accepted_at.map(|t| t.to_rfc3339()),
    })
    .into_response();
    Ok((resp, entry))
}

#[utoipa::path(
    operation_id = "metadata_accept_issue",    post,
    path = "/series/{slug}/issues/{issue_slug}/metadata/accept",
    params(("slug" = String, Path), ("issue_slug" = String, Path)),
    responses(
        (status = 200, body = AcceptMetadataResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "issue not found"),
    )
)]
#[handler]
pub async fn accept_issue_metadata(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path((slug, issue_slug)): Path<(String, String)>,
) -> Response {
    let (resp, entry) =
        match set_issue_metadata_accepted(&app, &user, &ctx, &slug, &issue_slug, true).await {
            Ok(done) => done,
            Err(resp) => return resp,
        };
    crate::audit::record(&app.db, entry).await;
    resp
}

#[utoipa::path(
    operation_id = "metadata_unaccept_issue",    delete,
    path = "/series/{slug}/issues/{issue_slug}/metadata/accept",
    params(("slug" = String, Path), ("issue_slug" = String, Path)),
    responses(
        (status = 200, body = AcceptMetadataResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "issue not found"),
    )
)]
#[handler]
pub async fn unaccept_issue_metadata(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path((slug, issue_slug)): Path<(String, String)>,
) -> Response {
    let (resp, entry) =
        match set_issue_metadata_accepted(&app, &user, &ctx, &slug, &issue_slug, false).await {
            Ok(done) => done,
            Err(resp) => return resp,
        };
    crate::audit::record(&app.db, entry).await;
    resp
}

// ───────── /series/{slug}/metadata/proposed-diff ─────────

/// Diff request — mirrors the [`ApplyRequest`] shape so the client
/// can preview exactly what the apply would do. M5 preview pane.
#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct ProposedDiffQuery {
    pub run_id: Uuid,
    pub ordinal: i32,
    #[serde(default = "default_fill_missing")]
    pub mode: ApplyMode,
    #[serde(default)]
    pub override_user_edits: bool,
}

fn make_diff_args(q: &ProposedDiffQuery) -> ApplyArgs {
    ApplyArgs {
        run_id: q.run_id,
        ordinal: q.ordinal,
        mode: q.mode,
        apply_cover: false, // diff doesn't preview cover bytes — keep it cheap
        cover_overwrite_policy: crate::metadata::writers::CoverOverwritePolicy::WhenMissing,
        override_user_edits: q.override_user_edits,
        actor_id: None,
        selected_fields: None,
        override_external_id_sources: std::collections::HashSet::new(),
    }
}

fn map_diff_err(e: apply::ApplyError) -> Response {
    use apply::ApplyError;
    match e {
        ApplyError::CandidateNotFound { .. } => error(
            StatusCode::NOT_FOUND,
            "metadata.candidate_not_found",
            "candidate not found",
        ),
        ApplyError::SeriesGone => error(
            StatusCode::NOT_FOUND,
            "series.not_found",
            "series no longer exists",
        ),
        ApplyError::IssueGone => error(
            StatusCode::NOT_FOUND,
            "issue.not_found",
            "issue no longer exists",
        ),
        ApplyError::InvalidScope(msg) => {
            error(StatusCode::BAD_REQUEST, "metadata.invalid_scope", &msg)
        }
        ApplyError::Provider(_) => error(
            StatusCode::BAD_GATEWAY,
            "metadata.provider",
            "upstream provider error",
        ),
        ApplyError::Db(_) | ApplyError::Io(_) => {
            error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal")
        }
    }
}

#[utoipa::path(
    operation_id = "metadata_proposed_diff_series",
    get,
    path = "/series/{slug}/metadata/proposed-diff",
    params(("slug" = String, Path), ProposedDiffQuery),
    responses(
        (status = 200, body = DiffResp),
        (status = 400, description = "invalid run scope"),
        (status = 404, description = "series / run / candidate not found"),
        (status = 502, description = "provider error"),
    )
)]
#[handler]
pub async fn proposed_diff_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Path(slug): Path<String>,
    Query(q): Query<ProposedDiffQuery>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if !crate::library::access::series_page_visible(&app, &user, &s).await {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }
    // Sanity-check run scope before paying the provider round trip.
    let Some(run) = orchestrator::fetch_run(&app.db, q.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::SERIES
        || run.scope_entity_id.as_deref() != Some(s.id.to_string().as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this series",
        );
    }
    match diff::compute_series_diff(&app, make_diff_args(&q)).await {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => map_diff_err(e),
    }
}

// ───────── /series/{slug}/metadata/apply ─────────

/// The request-time audit row for a queued single apply (E16). The job
/// writes its own `admin.{series,issue}.metadata_apply[_force]` row once
/// it runs; this one records that the admin asked, which also covers a job
/// that is later cancelled or never claims the mutex.
fn apply_queued_audit_entry(
    ctx: &RequestContext,
    actor_id: Uuid,
    scope: &'static str,
    entity_id: String,
    req: &ApplyRequest,
) -> crate::audit::AuditEntry<'static> {
    crate::audit::AuditEntry {
        actor_id,
        action: if scope == "series" {
            "admin.series.metadata_apply_queued"
        } else {
            "admin.issue.metadata_apply_queued"
        },
        target_type: Some(scope),
        target_id: Some(entity_id),
        payload: serde_json::json!({
            "run_id": req.run_id,
            "ordinal": req.ordinal,
            "mode": req.mode,
            "override_user_edits": req.override_user_edits,
            "override_external_id_sources": req.override_external_id_sources,
        }),
        ip: ctx.ip_string(),
        user_agent: ctx.user_agent.clone(),
    }
}

#[utoipa::path(
    operation_id = "metadata_apply_series",    post,
    path = "/series/{slug}/metadata/apply",
    params(("slug" = String, Path)),
    request_body = ApplyRequest,
    responses(
        (status = 202, body = ApplyAcceptedResp),
        (status = 400, description = "candidate not found / no providers"),
        (status = 403, description = "admin only"),
        (status = 404, description = "series / run not found"),
        (status = 502, description = "queue error"),
    )
)]
#[handler]
pub async fn apply_series(
    State(app): State<AppState>,
    // E16: admin-only. Records `admin.series.metadata_apply_queued`; the
    // job adds `admin.series.metadata_apply[_force]` with this admin as actor.
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    // SE-3 (WP-6.3): `override_user_edits` is admin-gated by the extractor.
    AdminGatedOverride(req): AdminGatedOverride<ApplyRequest>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    // Validate the run belongs to this series + the candidate exists.
    let Some(run) = orchestrator::fetch_run(&app.db, req.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::SERIES
        || run.scope_entity_id.as_deref() != Some(s.id.to_string().as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this series",
        );
    }
    if entity::metadata_run_candidate::Entity::find_by_id((req.run_id, req.ordinal))
        .one(&app.db)
        .await
        .ok()
        .flatten()
        .is_none()
    {
        return error(
            StatusCode::BAD_REQUEST,
            "metadata.candidate_not_found",
            "no candidate with that ordinal",
        );
    }

    use apalis::prelude::TaskSink;
    let mut storage = app.jobs.metadata_apply_series_storage.clone();
    if let Err(e) = storage
        .push(metadata_apply::ApplySeriesJob {
            run_id: req.run_id,
            ordinal: req.ordinal,
            series_id: s.id,
            mode: req.mode,
            apply_cover: req.apply_cover,
            cover_overwrite_policy: req.cover_overwrite_policy.into(),
            override_user_edits: req.override_user_edits,
            actor_id: Some(user.id),
            actor_ip: ctx.ip_string(),
            actor_ua: ctx.user_agent.clone(),
            selected_fields: req
                .selected_fields
                .clone()
                .map(std::collections::HashSet::from_iter),
            override_external_id_sources: req
                .override_external_id_sources
                .iter()
                .cloned()
                .collect(),
            is_auto: false,
            composite: None,
            bulk: false,
            attempt: 0,
        })
        .await
    {
        tracing::error!(error = %e, "metadata_apply series: push failed");
        return error(
            StatusCode::BAD_GATEWAY,
            "metadata.queue",
            "queue push failed",
        );
    }
    crate::audit::record(
        &app.db,
        apply_queued_audit_entry(&ctx, user.id, "series", s.id.to_string(), &req),
    )
    .await;

    (
        StatusCode::ACCEPTED,
        Json(ApplyAcceptedResp {
            run_id: req.run_id,
            ordinal: req.ordinal,
            series_id: s.id,
            issue_id: None,
            status: "queued".into(),
        }),
    )
        .into_response()
}

// ───────── /series/{slug}/issues/{issue_slug}/metadata/proposed-diff ─────────

#[utoipa::path(
    operation_id = "metadata_proposed_diff_issue",
    get,
    path = "/series/{slug}/issues/{issue_slug}/metadata/proposed-diff",
    params(
        ("slug" = String, Path),
        ("issue_slug" = String, Path),
        ProposedDiffQuery,
    ),
    responses(
        (status = 200, body = DiffResp),
        (status = 400, description = "invalid run scope"),
        (status = 404, description = "issue / run / candidate not found"),
        (status = 502, description = "provider error"),
    )
)]
#[handler]
pub async fn proposed_diff_issue(
    State(app): State<AppState>,
    user: CurrentUser,
    Path((slug, issue_slug)): Path<(String, String)>,
    Query(q): Query<ProposedDiffQuery>,
) -> Response {
    let (_, i) = match visible_series_issue(&app, &user, &slug, &issue_slug).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };
    let Some(run) = orchestrator::fetch_run(&app.db, q.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::ISSUE
        || run.scope_entity_id.as_deref() != Some(i.id.as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this issue",
        );
    }
    match diff::compute_issue_diff(&app, make_diff_args(&q)).await {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => map_diff_err(e),
    }
}

// ───────── composite (multi-provider) diff ─────────

/// Query for the composite compare view. `include` is a comma-separated
/// list of candidate ordinals (`?include=0,2`); `serde_urlencoded`
/// (axum's `Query`) can't decode repeated keys into a `Vec`, so this is
/// a single string we split ourselves. Omitting it falls back to the
/// best (lowest-ordinal) candidate per provider.
#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct CompositeDiffQuery {
    pub run_id: Uuid,
    #[serde(default = "default_fill_missing")]
    pub mode: ApplyMode,
    #[serde(default)]
    pub override_user_edits: bool,
    #[serde(default)]
    pub include: Option<String>,
}

/// Parse the comma-separated `include` param into candidate ordinals,
/// dropping any non-integer token.
fn parse_include(raw: &Option<String>) -> Vec<i32> {
    raw.as_deref()
        .map(|s| {
            s.split(',')
                .filter_map(|t| t.trim().parse::<i32>().ok())
                .collect()
        })
        .unwrap_or_default()
}

#[utoipa::path(
    operation_id = "metadata_composite_diff_series",
    get,
    path = "/series/{slug}/metadata/composite-diff",
    params(("slug" = String, Path), CompositeDiffQuery),
    responses(
        (status = 200, body = crate::metadata::composite::CompositeDiffResp),
        (status = 400, description = "invalid run scope"),
        (status = 404, description = "series / run not found"),
    )
)]
#[handler]
pub async fn composite_diff_series(
    State(app): State<AppState>,
    user: CurrentUser,
    Path(slug): Path<String>,
    Query(q): Query<CompositeDiffQuery>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    if !crate::library::access::series_page_visible(&app, &user, &s).await {
        return error(StatusCode::NOT_FOUND, "not_found", "series not found");
    }
    let Some(run) = orchestrator::fetch_run(&app.db, q.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::SERIES
        || run.scope_entity_id.as_deref() != Some(s.id.to_string().as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this series",
        );
    }
    match crate::metadata::composite::compute_composite_diff(
        &app,
        q.run_id,
        q.mode,
        q.override_user_edits,
        &parse_include(&q.include),
    )
    .await
    {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => map_diff_err(e),
    }
}

#[utoipa::path(
    operation_id = "metadata_composite_diff_issue",
    get,
    path = "/series/{slug}/issues/{issue_slug}/metadata/composite-diff",
    params(("slug" = String, Path), ("issue_slug" = String, Path), CompositeDiffQuery),
    responses(
        (status = 200, body = crate::metadata::composite::CompositeDiffResp),
        (status = 400, description = "invalid run scope"),
        (status = 404, description = "issue / run not found"),
    )
)]
#[handler]
pub async fn composite_diff_issue(
    State(app): State<AppState>,
    user: CurrentUser,
    Path((slug, issue_slug)): Path<(String, String)>,
    Query(q): Query<CompositeDiffQuery>,
) -> Response {
    let (_, i) = match visible_series_issue(&app, &user, &slug, &issue_slug).await {
        Ok(found) => found,
        Err(resp) => return resp,
    };
    let Some(run) = orchestrator::fetch_run(&app.db, q.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::ISSUE
        || run.scope_entity_id.as_deref() != Some(i.id.as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this issue",
        );
    }
    match crate::metadata::composite::compute_composite_diff(
        &app,
        q.run_id,
        q.mode,
        q.override_user_edits,
        &parse_include(&q.include),
    )
    .await
    {
        Ok(resp) => Json(resp).into_response(),
        Err(e) => map_diff_err(e),
    }
}

// ───────── /series/{slug}/issues/{issue_slug}/metadata/apply ─────────

#[utoipa::path(
    operation_id = "metadata_apply_issue",    post,
    path = "/series/{slug}/issues/{issue_slug}/metadata/apply",
    params(("slug" = String, Path), ("issue_slug" = String, Path)),
    request_body = ApplyRequest,
    responses(
        (status = 202, body = ApplyAcceptedResp),
        (status = 400, description = "candidate not found / no providers"),
        (status = 403, description = "admin only"),
        (status = 404, description = "issue / run not found"),
        (status = 502, description = "queue error"),
    )
)]
#[handler]
pub async fn apply_issue(
    State(app): State<AppState>,
    // E16: admin-only. Records `admin.issue.metadata_apply_queued`; the
    // job adds `admin.issue.metadata_apply[_force]` with this admin as actor.
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path((slug, issue_slug)): Path<(String, String)>,
    // SE-3 (WP-6.3): `override_user_edits` is admin-gated by the extractor.
    AdminGatedOverride(req): AdminGatedOverride<ApplyRequest>,
) -> Response {
    let Some((_, i)) = find_series_issue(&app, &slug, &issue_slug).await else {
        return error(StatusCode::NOT_FOUND, "issue.not_found", "issue not found");
    };
    let Some(run) = orchestrator::fetch_run(&app.db, req.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::ISSUE
        || run.scope_entity_id.as_deref() != Some(i.id.as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this issue",
        );
    }
    if entity::metadata_run_candidate::Entity::find_by_id((req.run_id, req.ordinal))
        .one(&app.db)
        .await
        .ok()
        .flatten()
        .is_none()
    {
        return error(
            StatusCode::BAD_REQUEST,
            "metadata.candidate_not_found",
            "no candidate with that ordinal",
        );
    }

    use apalis::prelude::TaskSink;
    let mut storage = app.jobs.metadata_apply_issue_storage.clone();
    if let Err(e) = storage
        .push(metadata_apply::ApplyIssueJob {
            run_id: req.run_id,
            ordinal: req.ordinal,
            issue_id: i.id.clone(),
            mode: req.mode,
            apply_cover: req.apply_cover,
            cover_overwrite_policy: req.cover_overwrite_policy.into(),
            override_user_edits: req.override_user_edits,
            actor_id: Some(user.id),
            actor_ip: ctx.ip_string(),
            actor_ua: ctx.user_agent.clone(),
            selected_fields: req
                .selected_fields
                .clone()
                .map(std::collections::HashSet::from_iter),
            override_external_id_sources: req
                .override_external_id_sources
                .iter()
                .cloned()
                .collect(),
            is_auto: false,
            composite: None,
            attempt: 0,
        })
        .await
    {
        tracing::error!(error = %e, "metadata_apply issue: push failed");
        return error(
            StatusCode::BAD_GATEWAY,
            "metadata.queue",
            "queue push failed",
        );
    }
    crate::audit::record(
        &app.db,
        apply_queued_audit_entry(&ctx, user.id, "issue", i.id.clone(), &req),
    )
    .await;

    (
        StatusCode::ACCEPTED,
        Json(ApplyAcceptedResp {
            run_id: req.run_id,
            ordinal: req.ordinal,
            series_id: i.series_id,
            issue_id: Some(i.id.clone()),
            status: "queued".into(),
        }),
    )
        .into_response()
}

// ───────── /libraries/{slug}/metadata/refresh ─────────

#[derive(Debug, Deserialize, utoipa::IntoParams)]
pub struct RefreshLibraryQuery {
    /// `unmatched` | `stale` | `all` | `recent` (default `stale`).
    /// `unmatched` is the cheapest scope and the right default for
    /// "I just added a library, get me caught up". `stale` is what
    /// the weekly cron uses. `all` is the operator escape hatch.
    /// `recent` mirrors the Mylar "last N days" window.
    #[serde(default = "default_refresh_scope")]
    pub scope: String,
}

fn default_refresh_scope() -> String {
    "stale".to_owned()
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct RefreshLibraryResp {
    pub library_id: Uuid,
    pub scope: String,
    pub series_eligible: usize,
    pub jobs_enqueued: usize,
    pub jobs_coalesced: usize,
    pub jobs_failed: usize,
    /// The opt-in issue-level refresh (`metadata.issue_refresh_enabled`):
    /// stale covered issues re-fetched by direct lookup into a Review
    /// batch. `enabled: false` when the setting is off.
    pub issue_refresh: refresh::IssueRefreshOutcome,
}

#[utoipa::path(
    operation_id = "metadata_refresh_library",
    post,
    path = "/libraries/{slug}/metadata/refresh",
    params(("slug" = String, Path), RefreshLibraryQuery),
    responses(
        (status = 202, body = RefreshLibraryResp),
        (status = 400, description = "unknown scope"),
        (status = 403, description = "admin only"),
        (status = 404, description = "library not found"),
    )
)]
#[handler]
pub async fn refresh_library_metadata(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    Query(q): Query<RefreshLibraryQuery>,
) -> Response {
    let lib = match crate::api::libraries::find_by_slug(&app.db, &slug).await {
        Ok(l) => l,
        Err(resp) => return resp,
    };
    let Ok(scope) = q.scope.parse::<RefreshScope>() else {
        return error(
            StatusCode::BAD_REQUEST,
            "metadata.invalid_scope",
            "scope must be one of: unmatched, stale, all, recent",
        );
    };
    let series = refresh::fan_out_scope(
        &app,
        lib.id,
        scope,
        orchestrator::trigger_kind::BULK_ACTION,
        None,
    )
    .await;
    let series = match series {
        Ok(o) => o,
        Err(e) => {
            tracing::error!(error = %e, library_id = %lib.id, "metadata refresh fan-out failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    // Issue level, behind `metadata.issue_refresh_enabled` (off ⇒ no-op).
    let issue_refresh = refresh::fan_out_issue_refresh(
        &app,
        lib.id,
        orchestrator::trigger_kind::BULK_ACTION,
        Some(user.id),
    )
    .await;
    // The series jobs are already queued, so the row is written even when
    // the issue-level fan-out failed (its error lands in the payload).
    crate::audit::record(
        &app.db,
        crate::audit::AuditEntry {
            actor_id: user.id,
            action: "admin.library.metadata_refresh",
            target_type: Some("library"),
            target_id: Some(lib.id.to_string()),
            payload: serde_json::json!({
                "scope": scope.as_str(),
                "series_eligible": series.series_eligible,
                "jobs_enqueued": series.jobs_enqueued,
                "jobs_coalesced": series.jobs_coalesced,
                "jobs_failed": series.jobs_failed,
                "issue_refresh": match &issue_refresh {
                    Ok(o) => serde_json::json!(o),
                    Err(e) => serde_json::json!({ "error": e.to_string() }),
                },
            }),
            ip: ctx.ip_string(),
            user_agent: ctx.user_agent.clone(),
        },
    )
    .await;
    match issue_refresh {
        Ok(issue_refresh) => (
            StatusCode::ACCEPTED,
            Json(RefreshLibraryResp {
                library_id: lib.id,
                scope: scope.as_str().to_owned(),
                series_eligible: series.series_eligible,
                jobs_enqueued: series.jobs_enqueued,
                jobs_coalesced: series.jobs_coalesced,
                jobs_failed: series.jobs_failed,
                issue_refresh,
            }),
        )
            .into_response(),
        Err(e) => {
            tracing::error!(error = %e, library_id = %lib.id, "metadata refresh fan-out failed");
            error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal")
        }
    }
}

// ───────── helpers ─────────

// ───────── composite (multi-provider) apply ─────────

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CompositeFieldSource {
    /// `MetadataField::key()`.
    pub field: String,
    /// Candidate `ordinal` (unique within the run) whose value wins this
    /// field.
    pub ordinal: i32,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct CompositeApplyRequest {
    pub run_id: Uuid,
    /// Per-field candidate picks. A field absent here is not applied.
    pub field_sources: Vec<CompositeFieldSource>,
    /// The candidate `ordinal`s that contribute. Their `applied_at` is
    /// flipped.
    pub included: Vec<i32>,
    #[serde(default = "default_fill_missing")]
    pub mode: ApplyMode,
    #[serde(default = "default_true")]
    pub apply_cover: bool,
    #[serde(default = "default_when_missing")]
    pub cover_overwrite_policy: ApplyCoverPolicy,
    #[serde(default)]
    pub override_user_edits: bool,
    #[serde(default)]
    pub override_external_id_sources: Vec<String>,
}

impl OverridesUserEdits for CompositeApplyRequest {
    fn override_user_edits(&self) -> bool {
        self.override_user_edits || !self.override_external_id_sources.is_empty()
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct CompositeApplyResp {
    pub run_id: Uuid,
    /// `applied` — the composite apply ran inline. When `enqueued_rewrite`
    /// is false the rows are current as of this response; when true the
    /// XML rewrite + scoped rescan are still in flight and the client
    /// waits for the matching `scan.completed` (post-audit T1.6).
    pub status: String,
    pub applied_fields: Vec<String>,
    pub variants_written: u32,
    pub enqueued_rewrite: bool,
    pub series_id: Uuid,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub issue_id: Option<String>,
}

fn cover_policy_to_writers(p: ApplyCoverPolicy) -> crate::metadata::writers::CoverOverwritePolicy {
    use crate::metadata::writers::CoverOverwritePolicy as W;
    match p {
        ApplyCoverPolicy::Never => W::Never,
        ApplyCoverPolicy::WhenMissing => W::WhenMissing,
        ApplyCoverPolicy::Always => W::Always,
    }
}

/// Translate a [`CompositeApplyRequest`] into the engine's
/// [`crate::metadata::composite::CompositeApplyArgs`]. Unknown source
/// tokens are dropped (validated against the run elsewhere).
fn make_composite_args(
    req: &CompositeApplyRequest,
    actor_id: Option<Uuid>,
) -> crate::metadata::composite::CompositeApplyArgs {
    let field_sources = req
        .field_sources
        .iter()
        .map(|fs| (fs.field.clone(), fs.ordinal))
        .collect();
    crate::metadata::composite::CompositeApplyArgs {
        run_id: req.run_id,
        field_sources,
        included: req.included.clone(),
        mode: req.mode,
        apply_cover: req.apply_cover,
        cover_overwrite_policy: cover_policy_to_writers(req.cover_overwrite_policy),
        override_user_edits: req.override_user_edits,
        override_external_id_sources: req.override_external_id_sources.iter().cloned().collect(),
        actor_id,
    }
}

/// The audit row for a composite apply; the admin-gated handlers record it
/// in their own bodies.
fn composite_audit_entry(
    ctx: &RequestContext,
    actor_id: Uuid,
    scope: &'static str,
    entity_id: String,
    req: &CompositeApplyRequest,
) -> crate::audit::AuditEntry<'static> {
    // SE-3 (WP-6.3): an override applies under the distinct `…_force`
    // action — same convention as `metadata_apply_force` on the single-
    // provider path — so the bypass of the user-precedence rule is visible
    // in the audit log's action column (and counted by the dashboard), not
    // only in the payload.
    let action = match (scope == "series", req.override_user_edits) {
        (true, false) => "admin.series.metadata_composite_apply",
        (true, true) => "admin.series.metadata_composite_apply_force",
        (false, false) => "admin.issue.metadata_composite_apply",
        (false, true) => "admin.issue.metadata_composite_apply_force",
    };
    let per_field: Vec<serde_json::Value> = req
        .field_sources
        .iter()
        .map(|fs| serde_json::json!({ "field": fs.field, "ordinal": fs.ordinal }))
        .collect();
    crate::audit::AuditEntry {
        actor_id,
        action,
        target_type: Some(scope),
        target_id: Some(entity_id),
        payload: serde_json::json!({
            "run_id": req.run_id,
            "per_field_sources": per_field,
            "override_user_edits": req.override_user_edits,
        }),
        ip: ctx.ip_string(),
        user_agent: ctx.user_agent.clone(),
    }
}

#[utoipa::path(
    operation_id = "metadata_composite_apply_series",
    post,
    path = "/series/{slug}/metadata/composite-apply",
    params(("slug" = String, Path)),
    request_body = CompositeApplyRequest,
    responses(
        (status = 200, body = CompositeApplyResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "series / run not found"),
    )
)]
#[handler]
pub async fn composite_apply_series(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    // SE-3 (WP-6.3): `override_user_edits` is admin-gated by the extractor.
    AdminGatedOverride(req): AdminGatedOverride<CompositeApplyRequest>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };
    let Some(run) = orchestrator::fetch_run(&app.db, req.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::SERIES
        || run.scope_entity_id.as_deref() != Some(s.id.to_string().as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this series",
        );
    }
    match crate::metadata::composite::apply_composite(
        &app,
        make_composite_args(&req, Some(user.id)),
    )
    .await
    {
        Ok(outcome) => {
            crate::audit::record(
                &app.db,
                composite_audit_entry(&ctx, user.id, "series", s.id.to_string(), &req),
            )
            .await;
            // The compare view's apply is a manual series match too.
            crate::jobs::provider_coverage::enqueue_after_series_apply(
                &app,
                s.id,
                req.run_id,
                Some(user.id),
                true,
            )
            .await;
            Json(CompositeApplyResp {
                run_id: req.run_id,
                status: "applied".into(),
                applied_fields: outcome.applied_fields,
                variants_written: outcome.variants_written,
                enqueued_rewrite: outcome.enqueued_rewrite,
                series_id: s.id,
                issue_id: None,
            })
            .into_response()
        }
        Err(e) => map_diff_err(e),
    }
}

#[utoipa::path(
    operation_id = "metadata_composite_apply_issue",
    post,
    path = "/series/{slug}/issues/{issue_slug}/metadata/composite-apply",
    params(("slug" = String, Path), ("issue_slug" = String, Path)),
    request_body = CompositeApplyRequest,
    responses(
        (status = 200, body = CompositeApplyResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "issue / run not found"),
    )
)]
#[handler]
pub async fn composite_apply_issue(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path((slug, issue_slug)): Path<(String, String)>,
    // SE-3 (WP-6.3): `override_user_edits` is admin-gated by the extractor.
    AdminGatedOverride(req): AdminGatedOverride<CompositeApplyRequest>,
) -> Response {
    let Some((_, i)) = find_series_issue(&app, &slug, &issue_slug).await else {
        return error(StatusCode::NOT_FOUND, "issue.not_found", "issue not found");
    };
    let Some(run) = orchestrator::fetch_run(&app.db, req.run_id)
        .await
        .ok()
        .flatten()
    else {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "no such run",
        );
    };
    if run.scope != orchestrator::scope::ISSUE
        || run.scope_entity_id.as_deref() != Some(i.id.as_str())
    {
        return error(
            StatusCode::NOT_FOUND,
            "metadata.run_not_found",
            "run does not belong to this issue",
        );
    }
    match crate::metadata::composite::apply_composite(
        &app,
        make_composite_args(&req, Some(user.id)),
    )
    .await
    {
        Ok(outcome) => {
            crate::audit::record(
                &app.db,
                composite_audit_entry(&ctx, user.id, "issue", i.id.clone(), &req),
            )
            .await;
            Json(CompositeApplyResp {
                run_id: req.run_id,
                status: "applied".into(),
                applied_fields: outcome.applied_fields,
                variants_written: outcome.variants_written,
                enqueued_rewrite: outcome.enqueued_rewrite,
                series_id: i.series_id,
                issue_id: Some(i.id.clone()),
            })
            .into_response()
        }
        Err(e) => map_diff_err(e),
    }
}

// ───────── bulk-fetch batches (refine-bulk-metadata M1) ─────────

/// Response for the batch-create endpoints. Mirrors [`refresh::RefreshOutcome`] plus the
/// new `batch_id` the caller deep-links the Review queue to.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchCreatedResp {
    pub batch_id: Uuid,
    /// Child runs created under this batch (the progress denominator).
    pub items_total: usize,
    pub jobs_enqueued: usize,
    /// Targets whose search coalesced onto an already-in-flight run (tracked
    /// under that run, not this batch).
    pub jobs_coalesced: usize,
    pub jobs_failed: usize,
    /// Issues the request's scope covers (series batches; `0` for the
    /// selection / saved-view batches, which have no cap remainder).
    pub eligible: usize,
    /// `scope=all` only: eligible issues skipped because they were
    /// searched in the last 24 hours (a re-trigger walks on).
    pub recently_fetched: usize,
    /// Eligible issues this batch did not reach (the 200-per-run cap): a
    /// second request with the same scope fetches them.
    pub remainder: usize,
}

/// Insert a `metadata_batch` row in the `running` state. `items_total` is
/// updated to the enqueued child count after fan-out.
async fn insert_metadata_batch(
    db: &sea_orm::DatabaseConnection,
    scope: &str,
    library_id: Option<Uuid>,
    created_by: Option<Uuid>,
) -> Result<Uuid, sea_orm::DbErr> {
    // Bulk fetch always holds for review — children run as `manual` so
    // nothing auto-applies (the queue is the accept surface).
    insert_metadata_batch_with(
        db,
        scope,
        library_id,
        created_by,
        orchestrator::trigger_kind::MANUAL,
    )
    .await
}

/// [`insert_metadata_batch`] with the children's trigger kind. The
/// issue-level refresh (`metadata::refresh::fan_out_issue_refresh`) uses
/// its own (`weekly_refresh` / `bulk_action`), so the library's existing
/// auto-apply rule still applies to its runs.
pub(crate) async fn insert_metadata_batch_with(
    db: &sea_orm::DatabaseConnection,
    scope: &str,
    library_id: Option<Uuid>,
    created_by: Option<Uuid>,
    trigger_kind: &str,
) -> Result<Uuid, sea_orm::DbErr> {
    use sea_orm::Set;
    let id = Uuid::now_v7();
    let am = entity::metadata_batch::ActiveModel {
        id: Set(id),
        library_id: Set(library_id),
        scope: Set(scope.to_owned()),
        trigger_kind: Set(trigger_kind.to_owned()),
        status: Set("running".to_owned()),
        items_total: Set(0),
        created_by: Set(created_by),
        created_at: Set(chrono::Utc::now().into()),
        ended_at: Set(None),
    };
    am.insert(db).await?;
    Ok(id)
}

/// Stamp the final child count on a batch once fan-out completes.
pub(crate) async fn set_batch_items_total(
    db: &sea_orm::DatabaseConnection,
    batch_id: Uuid,
    items_total: i32,
) {
    use sea_orm::Set;
    if let Ok(Some(row)) = entity::metadata_batch::Entity::find_by_id(batch_id)
        .one(db)
        .await
    {
        let mut am: entity::metadata_batch::ActiveModel = row.into();
        am.items_total = Set(items_total);
        let _ = am.update(db).await;
    }
}

/// `POST /series/{slug}/metadata/batch` — fan out a per-issue metadata search
/// over every active issue in the series, grouped under one `metadata_batch`
/// so progress + review happen in one place. Children run as `manual` (held
/// for review, never auto-applied).
/// Which issues a series metadata batch fans out over.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum SeriesBatchScope {
    /// Every active issue (the default — bare POST stays this).
    #[default]
    All,
    /// Only issues whose metadata completeness tier is not `complete`
    /// (i.e. `partial` or `needs_metadata`) — "missing or partial".
    Incomplete,
}

#[derive(Debug, Default, Deserialize, utoipa::IntoParams)]
pub struct SeriesBatchQuery {
    /// `all` (default) or `incomplete` (only partial / needs-metadata issues).
    #[serde(default)]
    #[param(inline)]
    pub scope: SeriesBatchScope,
}

#[utoipa::path(
    operation_id = "metadata_create_series_batch",    post,
    path = "/series/{slug}/metadata/batch",
    params(("slug" = String, Path), SeriesBatchQuery),
    responses(
        (status = 202, body = BatchCreatedResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "series not found"),
    )
)]
#[handler]
pub async fn create_series_batch(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    Query(q): Query<SeriesBatchQuery>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };

    let selection = match series_batch_selection(&app, s.id, q.scope).await {
        Ok(sel) => sel,
        Err(e) => {
            tracing::error!(error = %e, "create_series_batch: issue query failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    let issue_ids = selection.ids.clone();

    let batch_id =
        match insert_metadata_batch(&app.db, "series_issues", Some(s.library_id), Some(user.id))
            .await
        {
            Ok(id) => id,
            Err(e) => {
                tracing::error!(error = %e, "create_series_batch: batch insert failed");
                return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
            }
        };

    let outcome = fan_out_issue_batch(&app, &issue_ids, Some(user.id), batch_id).await;
    set_batch_items_total(&app.db, batch_id, outcome.jobs_enqueued as i32).await;
    crate::audit::record(
        &app.db,
        batch_created_audit_entry(
            &ctx,
            user.id,
            batch_id,
            "series",
            s.id.to_string(),
            &outcome,
        ),
    )
    .await;

    (
        StatusCode::ACCEPTED,
        Json(BatchCreatedResp {
            batch_id,
            items_total: outcome.jobs_enqueued,
            jobs_enqueued: outcome.jobs_enqueued,
            jobs_coalesced: outcome.jobs_coalesced,
            jobs_failed: outcome.jobs_failed,
            eligible: selection.eligible,
            recently_fetched: selection.recently_fetched,
            remainder: selection.remainder(),
        }),
    )
        .into_response()
}

/// What a series batch of a scope would fan out over, and what it leaves
/// behind — the cap is never silent.
#[derive(Debug, Clone, Default)]
pub(crate) struct SeriesBatchSelection {
    /// The issues this batch searches, in issue order, at most
    /// [`refresh::REFRESH_BATCH_CAP`].
    pub(crate) ids: Vec<String>,
    /// Issues the scope covers before the cap and the recent-fetch skip.
    pub(crate) eligible: usize,
    /// `all` only: eligible issues skipped because a search for them
    /// completed inside the last [`RECENT_FETCH_WINDOW_HOURS`] hours — a
    /// re-trigger walks on to the next chunk instead of repeating the
    /// first one.
    pub(crate) recently_fetched: usize,
}

impl SeriesBatchSelection {
    /// Eligible issues still unfetched after this batch (the cap's
    /// remainder): what a second run would take.
    pub(crate) fn remainder(&self) -> usize {
        self.eligible
            .saturating_sub(self.recently_fetched)
            .saturating_sub(self.ids.len())
    }
}

/// How long a completed issue search keeps that issue out of an `all`
/// batch. Matches the refresh flow's resume window (`series_refresh`),
/// so "fetch the remaining N" after a capped batch picks up exactly the
/// issues the first batch did not reach.
pub(crate) const RECENT_FETCH_WINDOW_HOURS: i64 = 24;

/// The issues a series metadata batch of `scope` fans out over (capped
/// like the library refresh fan-out), in issue order for `all`. Shared by
/// [`create_series_batch`] and the guided refresh's fetch estimate
/// (`api::series_refresh`) so the two can't drift. `all` skips issues
/// whose search completed in the last [`RECENT_FETCH_WINDOW_HOURS`]
/// hours, so a 247-issue series fetches #1–200 on the first click and
/// #201–247 on the second instead of #1–200 twice.
pub(crate) async fn series_batch_selection(
    app: &AppState,
    series_id: Uuid,
    scope: SeriesBatchScope,
) -> Result<SeriesBatchSelection, sea_orm::DbErr> {
    match scope {
        SeriesBatchScope::All => {
            let all: Vec<String> = issue::Entity::find()
                .select_only()
                .column(issue::Column::Id)
                .filter(issue::Column::SeriesId.eq(series_id))
                .filter(issue::Column::State.eq(issue::IssueState::Active))
                .filter(issue::Column::RemovedAt.is_null())
                .order_by_asc(issue::Column::SortNumber)
                .into_tuple::<String>()
                .all(&app.db)
                .await?;
            let eligible = all.len();
            let recent = recently_searched_issues(&app.db, &all).await?;
            let ids: Vec<String> = all
                .into_iter()
                .filter(|id| !recent.contains(id))
                .take(refresh::REFRESH_BATCH_CAP)
                .collect();
            Ok(SeriesBatchSelection {
                ids,
                eligible,
                recently_fetched: recent.len(),
            })
        }
        SeriesBatchScope::Incomplete => {
            use crate::metadata::completeness::CompletenessTier;
            // `incomplete` scores each active issue and keeps only the
            // non-complete ones; the scorer is shared with the series
            // Collection grid so the two can't drift. Issues whose
            // description is the series description (a series apply leaked
            // it before #974) are "complete" by presence, wrong by content:
            // they're re-fetched whatever their tier.
            let leaked = match series_description_leaks(&app.db, series_id).await {
                Ok(ids) => ids,
                Err(e) => {
                    tracing::warn!(error = %e, series_id = %series_id, "series batch: description-leak query failed; tier only");
                    std::collections::HashSet::new()
                }
            };
            let eligible: Vec<String> =
                crate::api::series::assess_series_issue_tiers(app, series_id)
                    .await
                    .into_iter()
                    // Skip Complete AND Accepted (operator marked it done, B4) — the
                    // "only missing or partial" scope shouldn't re-fetch either.
                    .filter(|(id, tier)| {
                        leaked.contains(id)
                            || !matches!(
                                tier,
                                CompletenessTier::Complete | CompletenessTier::Accepted
                            )
                    })
                    .map(|(id, _)| id)
                    .collect();
            let n = eligible.len();
            Ok(SeriesBatchSelection {
                ids: eligible
                    .into_iter()
                    .take(refresh::REFRESH_BATCH_CAP)
                    .collect(),
                eligible: n,
                recently_fetched: 0,
            })
        }
    }
}

/// Of `issue_ids`, those with an issue-scope search that completed inside
/// the last [`RECENT_FETCH_WINDOW_HOURS`] hours.
async fn recently_searched_issues(
    db: &sea_orm::DatabaseConnection,
    issue_ids: &[String],
) -> Result<std::collections::HashSet<String>, sea_orm::DbErr> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    if issue_ids.is_empty() {
        return Ok(std::collections::HashSet::new());
    }
    let since = chrono::Utc::now() - chrono::Duration::hours(RECENT_FETCH_WINDOW_HOURS);
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            "SELECT DISTINCT scope_entity_id FROM metadata_run \
              WHERE scope = 'issue' AND status = 'completed' \
                AND started_at >= $1 AND scope_entity_id = ANY($2)",
            [since.into(), issue_ids.to_vec().into()],
        ))
        .await?;
    rows.into_iter()
        .map(|r| r.try_get::<String>("", "scope_entity_id"))
        .collect()
}

/// Active issues of a series whose description duplicates the series
/// description — the leak a series apply caused before #974 (see
/// `docs/dev/metadata-sidecar-writeback.md` § "Repairing issues a series
/// apply overwrote"; this is its strict detection query, scoped to one
/// series). Texts compare HTML-stripped, whitespace-collapsed and
/// case-folded against the `series` row's summary or any cached provider
/// series record matched to it. The text must also be shared by at least
/// two issues (a one-shot's issue and series blurbs can legitimately
/// match), and an issue whose description a user pinned is never
/// selected.
async fn series_description_leaks(
    db: &sea_orm::DatabaseConnection,
    series_id: Uuid,
) -> Result<std::collections::HashSet<String>, sea_orm::DbErr> {
    use sea_orm::{ConnectionTrait, DbBackend, Statement};
    const SQL: &str = r#"
WITH norm_issue AS (
  SELECT i.id AS issue_id,
         lower(btrim(regexp_replace(regexp_replace(i.summary, '<[^>]*>', ' ', 'g'), '\s+', ' ', 'g'))) AS txt
  FROM issues i
  WHERE i.series_id = $1 AND i.removed_at IS NULL AND i.state = 'active'
    AND i.summary IS NOT NULL
),
series_texts AS (
  SELECT lower(btrim(regexp_replace(regexp_replace(s.summary, '<[^>]*>', ' ', 'g'), '\s+', ' ', 'g'))) AS txt
  FROM series s WHERE s.id = $1 AND s.summary IS NOT NULL
  UNION
  SELECT lower(btrim(regexp_replace(regexp_replace(c.payload->>'description', '<[^>]*>', ' ', 'g'), '\s+', ' ', 'g')))
  FROM external_ids x
  JOIN metadata_cache c
    ON c.entity = 'series' AND c.provider = x.source AND c.external_id = x.external_id
  WHERE x.entity_type = 'series' AND x.entity_id = $1::text
    AND c.payload->>'description' IS NOT NULL
),
dup AS (
  SELECT txt FROM norm_issue WHERE txt <> '' GROUP BY txt HAVING count(*) >= 2
)
SELECT n.issue_id
FROM norm_issue n
JOIN dup d ON d.txt = n.txt
WHERE EXISTS (SELECT 1 FROM series_texts st WHERE st.txt = n.txt)
  AND NOT EXISTS (
    SELECT 1 FROM field_provenance fp
    WHERE fp.entity_type = 'issue' AND fp.entity_id = n.issue_id
      AND fp.field IN ('description', 'summary') AND fp.set_by = 'user')
"#;
    let rows = db
        .query_all_raw(Statement::from_sql_and_values(
            DbBackend::Postgres,
            SQL,
            [series_id.into()],
        ))
        .await?;
    Ok(rows
        .into_iter()
        .filter_map(|r| r.try_get::<String>("", "issue_id").ok())
        .collect())
}

/// `POST /series/{slug}/metadata/batch/selection` request — the hand-picked
/// subset of issues to search (the grid multi-select). Ids that don't belong
/// to the series (or aren't active) drop out server-side, so a stale / forged
/// id is a no-op rather than an error.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SeriesSelectionBatchReq {
    pub issue_ids: Vec<String>,
}

/// `POST /series/{slug}/metadata/batch/selection` — fan out a metadata search
/// over a hand-picked subset of the series' issues, grouped under one
/// `metadata_batch`. The multi-select "Fetch metadata" action routes here so
/// the bulk fetch is no longer fire-and-forget: the caller deep-links the
/// Review queue to the returned `batch_id` (B5). Access is gated at the series
/// library; the id list is intersected with the series' active issues, so the
/// scope can't be widened past what the series page already exposes.
#[utoipa::path(
    operation_id = "metadata_create_series_selection_batch",    post,
    path = "/series/{slug}/metadata/batch/selection",
    request_body = SeriesSelectionBatchReq,
    responses(
        (status = 202, body = BatchCreatedResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "series not found"),
    )
)]
#[handler]
pub async fn create_series_selection_batch(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(slug): Path<String>,
    Json(req): Json<SeriesSelectionBatchReq>,
) -> Response {
    let s = match crate::api::series::find_by_slug(&app.db, &slug).await {
        Ok(s) => s,
        Err(resp) => return resp,
    };

    // Intersect the requested ids with this series' active issues — a foreign
    // or stale id simply drops out. Capped like the other fan-outs.
    let issue_ids: Vec<String> = if req.issue_ids.is_empty() {
        Vec::new()
    } else {
        match issue::Entity::find()
            .filter(issue::Column::SeriesId.eq(s.id))
            .filter(issue::Column::State.eq(issue::IssueState::Active))
            .filter(issue::Column::RemovedAt.is_null())
            .filter(issue::Column::Id.is_in(req.issue_ids.iter().cloned()))
            .order_by_asc(issue::Column::SortNumber)
            .limit(refresh::REFRESH_BATCH_CAP as u64)
            .all(&app.db)
            .await
        {
            Ok(rows) => rows.into_iter().map(|r| r.id).collect(),
            Err(e) => {
                tracing::error!(error = %e, "create_series_selection_batch: issue query failed");
                return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
            }
        }
    };

    let batch_id =
        match insert_metadata_batch(&app.db, "series_issues", Some(s.library_id), Some(user.id))
            .await
        {
            Ok(id) => id,
            Err(e) => {
                tracing::error!(error = %e, "create_series_selection_batch: batch insert failed");
                return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
            }
        };

    let outcome = fan_out_issue_batch(&app, &issue_ids, Some(user.id), batch_id).await;
    set_batch_items_total(&app.db, batch_id, outcome.jobs_enqueued as i32).await;
    crate::audit::record(
        &app.db,
        batch_created_audit_entry(
            &ctx,
            user.id,
            batch_id,
            "series_selection",
            s.id.to_string(),
            &outcome,
        ),
    )
    .await;

    (
        StatusCode::ACCEPTED,
        Json(BatchCreatedResp {
            batch_id,
            items_total: outcome.jobs_enqueued,
            jobs_enqueued: outcome.jobs_enqueued,
            jobs_coalesced: outcome.jobs_coalesced,
            jobs_failed: outcome.jobs_failed,
            eligible: 0,
            recently_fetched: 0,
            remainder: 0,
        }),
    )
        .into_response()
}

/// Tally for an issue-batch fan-out.
struct FanOutTally {
    jobs_enqueued: usize,
    jobs_coalesced: usize,
    jobs_failed: usize,
}

/// The audit row for a batch create (E16): `source` names the endpoint
/// (`series` / `series_selection` / `saved_view`) and `source_id` the
/// series or saved view it fanned out over. The admin-gated handlers
/// record it in their own bodies.
fn batch_created_audit_entry(
    ctx: &RequestContext,
    actor_id: Uuid,
    batch_id: Uuid,
    source: &'static str,
    source_id: String,
    tally: &FanOutTally,
) -> crate::audit::AuditEntry<'static> {
    crate::audit::AuditEntry {
        actor_id,
        action: "admin.metadata_batch.create",
        target_type: Some("metadata_batch"),
        target_id: Some(batch_id.to_string()),
        payload: serde_json::json!({
            "source": source,
            "source_id": source_id,
            "jobs_enqueued": tally.jobs_enqueued,
            "jobs_coalesced": tally.jobs_coalesced,
            "jobs_failed": tally.jobs_failed,
        }),
        ip: ctx.ip_string(),
        user_agent: ctx.user_agent.clone(),
    }
}

/// How many per-issue enqueues a batch fan-out runs at once. Each is a
/// handful of DB round-trips plus a Redis push; serially, a 200-issue
/// batch could outlast the 60 s JSON timeout on a loaded host (which
/// drops the handler mid-fan-out). `buffered` keeps results — and
/// roughly the push order — in issue order.
pub(crate) const FAN_OUT_CONCURRENCY: usize = 8;

/// Enqueue a per-issue search for each id under `batch_id`, honoring the
/// per-entity coalesce gate. Children run as `manual`.
async fn fan_out_issue_batch(
    app: &AppState,
    issue_ids: &[String],
    triggered_by: Option<Uuid>,
    batch_id: Uuid,
) -> FanOutTally {
    use futures::StreamExt;
    let mut jobs_enqueued = 0usize;
    let mut jobs_coalesced = 0usize;
    let mut jobs_failed = 0usize;
    // Owned values: a closure borrowing `app` / the ids is not general
    // enough for the `Send` bound on handler futures.
    let mut results = futures::stream::iter(issue_ids.to_vec())
        .map(|id| {
            let app = app.clone();
            async move {
                let r = metadata_search::enqueue_issue_search(
                    &app,
                    &id,
                    triggered_by,
                    orchestrator::trigger_kind::MANUAL,
                    Some(batch_id),
                )
                .await;
                (id, r)
            }
        })
        .buffered(FAN_OUT_CONCURRENCY);
    while let Some((id, r)) = results.next().await {
        match r {
            Ok(o) if o.coalesced => jobs_coalesced += 1,
            Ok(_) => jobs_enqueued += 1,
            Err(e) => {
                tracing::warn!(issue_id = %id, error = %e, "issue batch fan-out: enqueue failed");
                jobs_failed += 1;
            }
        }
    }
    FanOutTally {
        jobs_enqueued,
        jobs_coalesced,
        jobs_failed,
    }
}

/// Request for the saved-view batch endpoint.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct SavedViewBatchReq {
    pub saved_view_id: Uuid,
}

/// `POST /metadata/batch/saved-view` — fan out a metadata search over the
/// targets of a saved view: a filter/smart view searches each matching series;
/// a CBL reading list searches each issue. One `metadata_batch` groups them.
#[utoipa::path(
    operation_id = "metadata_create_saved_view_batch",    post,
    path = "/metadata/batch/saved-view",
    request_body = SavedViewBatchReq,
    responses(
        (status = 202, body = BatchCreatedResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "saved view not found"),
    )
)]
#[handler]
pub async fn create_saved_view_batch(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Json(req): Json<SavedViewBatchReq>,
) -> Response {
    match crate::api::saved_views::resolve_metadata_batch_targets(&app, &user, req.saved_view_id)
        .await
    {
        Ok(BatchTargets::Series(series_ids)) => {
            let batch_id =
                match insert_metadata_batch(&app.db, "saved_view", None, Some(user.id)).await {
                    Ok(id) => id,
                    Err(e) => {
                        tracing::error!(error = %e, "saved_view batch: insert failed");
                        return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
                    }
                };
            let mut t = FanOutTally {
                jobs_enqueued: 0,
                jobs_coalesced: 0,
                jobs_failed: 0,
            };
            for id in series_ids {
                match metadata_search::enqueue_series_search(
                    &app,
                    id,
                    Some(user.id),
                    orchestrator::trigger_kind::MANUAL,
                    Some(batch_id),
                )
                .await
                {
                    Ok(o) if o.coalesced => t.jobs_coalesced += 1,
                    Ok(_) => t.jobs_enqueued += 1,
                    Err(e) => {
                        tracing::warn!(series_id = %id, error = %e, "saved_view batch: enqueue failed");
                        t.jobs_failed += 1;
                    }
                }
            }
            set_batch_items_total(&app.db, batch_id, t.jobs_enqueued as i32).await;
            crate::audit::record(
                &app.db,
                batch_created_audit_entry(
                    &ctx,
                    user.id,
                    batch_id,
                    "saved_view",
                    req.saved_view_id.to_string(),
                    &t,
                ),
            )
            .await;
            (
                StatusCode::ACCEPTED,
                Json(BatchCreatedResp {
                    batch_id,
                    items_total: t.jobs_enqueued,
                    jobs_enqueued: t.jobs_enqueued,
                    jobs_coalesced: t.jobs_coalesced,
                    jobs_failed: t.jobs_failed,
                    eligible: 0,
                    recently_fetched: 0,
                    remainder: 0,
                }),
            )
                .into_response()
        }
        Ok(BatchTargets::Issues(issue_ids)) => {
            let batch_id =
                match insert_metadata_batch(&app.db, "saved_view", None, Some(user.id)).await {
                    Ok(id) => id,
                    Err(e) => {
                        tracing::error!(error = %e, "saved_view batch: insert failed");
                        return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
                    }
                };
            let outcome = fan_out_issue_batch(&app, &issue_ids, Some(user.id), batch_id).await;
            set_batch_items_total(&app.db, batch_id, outcome.jobs_enqueued as i32).await;
            crate::audit::record(
                &app.db,
                batch_created_audit_entry(
                    &ctx,
                    user.id,
                    batch_id,
                    "saved_view",
                    req.saved_view_id.to_string(),
                    &outcome,
                ),
            )
            .await;
            (
                StatusCode::ACCEPTED,
                Json(BatchCreatedResp {
                    batch_id,
                    items_total: outcome.jobs_enqueued,
                    jobs_enqueued: outcome.jobs_enqueued,
                    jobs_coalesced: outcome.jobs_coalesced,
                    jobs_failed: outcome.jobs_failed,
                    eligible: 0,
                    recently_fetched: 0,
                    remainder: 0,
                }),
            )
                .into_response()
        }
        Err(resp) => resp,
    }
}

/// Most issues one cross-series selection batch may name — the same cap as
/// every other issue fan-out ([`refresh::REFRESH_BATCH_CAP`]). Over it the
/// request is refused (422), never silently truncated.
pub const SELECTION_BATCH_MAX_ISSUES: usize = refresh::REFRESH_BATCH_CAP;
/// Most series one cross-series selection batch may name (the series-bulk
/// cap used by `/me/progress/series-bulk`).
pub const SELECTION_BATCH_MAX_SERIES: usize = 100;

/// `POST /metadata/batch/selection` request — a multi-select from any list
/// surface: issues and series, from any number of series and libraries.
#[derive(Debug, Deserialize, garde::Validate, utoipa::ToSchema)]
pub struct SelectionBatchReq {
    /// Issues to search one by one.
    #[serde(default)]
    #[garde(length(max = SELECTION_BATCH_MAX_ISSUES))]
    pub issue_ids: Vec<String>,
    /// Series to search at the series level.
    #[serde(default)]
    #[garde(length(max = SELECTION_BATCH_MAX_SERIES))]
    pub series_ids: Vec<Uuid>,
}

/// Selected issues that can be searched: active, not removed, in a series
/// that isn't soft-removed. Request order is kept, duplicates drop. Returns
/// `(issue_id, library_id)` pairs.
async fn resolve_selected_issues(
    db: &sea_orm::DatabaseConnection,
    ids: &[String],
) -> Result<Vec<(String, Uuid)>, sea_orm::DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let rows: Vec<(String, Uuid, Uuid)> = issue::Entity::find()
        .select_only()
        .column(issue::Column::Id)
        .column(issue::Column::SeriesId)
        .column(issue::Column::LibraryId)
        .filter(issue::Column::State.eq(issue::IssueState::Active))
        .filter(issue::Column::RemovedAt.is_null())
        .filter(issue::Column::Id.is_in(ids.iter().cloned()))
        .into_tuple()
        .all(db)
        .await?;
    let series_ids: Vec<Uuid> = rows.iter().map(|(_, s, _)| *s).collect();
    let live_series: std::collections::HashSet<Uuid> =
        crate::library::access::active_series_select()
            .select_only()
            .column(series::Column::Id)
            .filter(series::Column::Id.is_in(series_ids))
            .into_tuple::<Uuid>()
            .all(db)
            .await?
            .into_iter()
            .collect();
    let by_id: std::collections::HashMap<String, Uuid> = rows
        .into_iter()
        .filter(|(_, s, _)| live_series.contains(s))
        .map(|(id, _, lib)| (id, lib))
        .collect();
    let mut seen = std::collections::HashSet::new();
    Ok(ids
        .iter()
        .filter(|id| seen.insert(id.as_str()))
        .filter_map(|id| by_id.get(id).map(|lib| (id.clone(), *lib)))
        .collect())
}

/// Selected series that can be searched: not soft-removed. Request order is
/// kept, duplicates drop. Returns `(series_id, library_id)` pairs.
pub(crate) async fn resolve_selected_series(
    db: &sea_orm::DatabaseConnection,
    ids: &[Uuid],
) -> Result<Vec<(Uuid, Uuid)>, sea_orm::DbErr> {
    if ids.is_empty() {
        return Ok(Vec::new());
    }
    let by_id: std::collections::HashMap<Uuid, Uuid> =
        crate::library::access::active_series_select()
            .select_only()
            .column(series::Column::Id)
            .column(series::Column::LibraryId)
            .filter(series::Column::Id.is_in(ids.iter().copied()))
            .into_tuple::<(Uuid, Uuid)>()
            .all(db)
            .await?
            .into_iter()
            .collect();
    let mut seen = std::collections::HashSet::new();
    Ok(ids
        .iter()
        .filter(|id| seen.insert(**id))
        .filter_map(|id| by_id.get(id).map(|lib| (*id, *lib)))
        .collect())
}

/// `POST /metadata/batch/selection` — fan out a metadata search over a
/// multi-select from any list surface (library grid, search, collections,
/// reading lists, filter views): each selected issue gets an issue search,
/// each selected series a series search, all under one `metadata_batch` so
/// the caller can deep-link the Review queue to the returned `batch_id`.
/// Unknown, inactive and removed targets drop out; an all-empty request is
/// a 422. Children run as `manual`, so nothing auto-applies.
#[utoipa::path(
    operation_id = "metadata_create_selection_batch",    post,
    path = "/metadata/batch/selection",
    request_body = SelectionBatchReq,
    responses(
        (status = 202, body = BatchCreatedResp),
        (status = 403, description = "admin only"),
        (status = 422, description = "empty selection, or over the per-batch cap"),
    )
)]
#[handler]
pub async fn create_selection_batch(
    State(app): State<AppState>,
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Validated(req): Validated<SelectionBatchReq>,
) -> Response {
    if req.issue_ids.is_empty() && req.series_ids.is_empty() {
        return crate::api::validation("select at least one issue or series");
    }
    let (issues, series_targets) = match tokio::try_join!(
        resolve_selected_issues(&app.db, &req.issue_ids),
        resolve_selected_series(&app.db, &req.series_ids),
    ) {
        Ok(v) => v,
        Err(e) => {
            tracing::error!(error = %e, "create_selection_batch: target lookup failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };

    // Pin the batch to a library only when every target shares one.
    let mut libraries = issues
        .iter()
        .map(|(_, l)| *l)
        .chain(series_targets.iter().map(|(_, l)| *l));
    let library_id = libraries
        .next()
        .filter(|first| libraries.all(|l| l == *first));

    let batch_id =
        match insert_metadata_batch(&app.db, "selection", library_id, Some(user.id)).await {
            Ok(id) => id,
            Err(e) => {
                tracing::error!(error = %e, "create_selection_batch: batch insert failed");
                return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
            }
        };

    let issue_ids: Vec<String> = issues.into_iter().map(|(id, _)| id).collect();
    let mut tally = fan_out_issue_batch(&app, &issue_ids, Some(user.id), batch_id).await;
    for (series_id, _) in &series_targets {
        match metadata_search::enqueue_series_search(
            &app,
            *series_id,
            Some(user.id),
            orchestrator::trigger_kind::MANUAL,
            Some(batch_id),
        )
        .await
        {
            Ok(o) if o.coalesced => tally.jobs_coalesced += 1,
            Ok(_) => tally.jobs_enqueued += 1,
            Err(e) => {
                tracing::warn!(series_id = %series_id, error = %e, "selection batch: enqueue failed");
                tally.jobs_failed += 1;
            }
        }
    }
    set_batch_items_total(&app.db, batch_id, tally.jobs_enqueued as i32).await;
    crate::audit::record(
        &app.db,
        batch_created_audit_entry(
            &ctx,
            user.id,
            batch_id,
            "selection",
            format!(
                "{} issues, {} series",
                issue_ids.len(),
                series_targets.len()
            ),
            &tally,
        ),
    )
    .await;

    (
        StatusCode::ACCEPTED,
        Json(BatchCreatedResp {
            batch_id,
            items_total: tally.jobs_enqueued,
            jobs_enqueued: tally.jobs_enqueued,
            jobs_coalesced: tally.jobs_coalesced,
            jobs_failed: tally.jobs_failed,
            eligible: 0,
            recently_fetched: 0,
            remainder: 0,
        }),
    )
        .into_response()
}

// ───────── batch status + budget (refine-bulk-metadata M2) ─────────

/// Live aggregate over a batch's child runs.
#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct BatchAggregate {
    /// Children whose search has finalized (completed / failed / awaiting_quota).
    pub searched: i64,
    /// `single_good` — one strong match, ready for "Accept all strong".
    pub strong: i64,
    /// `multi_good` | `single_bad_cover` | `multi_bad_cover` — needs a look.
    pub needs_review: i64,
    pub no_match: i64,
    /// Children with an applied candidate.
    pub applied: i64,
    pub awaiting_quota: i64,
    pub failed: i64,
    /// Still queued / searching.
    pub in_flight: i64,
    /// Searched children where some provider didn't answer (failed, or
    /// never asked) — their match covers fewer than all providers.
    pub partial: i64,
    /// Per provider: how many searched children were answered by a direct
    /// lookup through series coverage vs a provider search (with why it
    /// fell back). Empty until a child that may use direct lookups has
    /// finished searching.
    pub lookups: Vec<BatchLookupCount>,
}

/// One provider's direct-lookup vs search tally across a batch.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchLookupCount {
    /// `"comicvine"` | `"metron"` | `"gcd"`.
    pub source: String,
    /// Issues answered from the provider series' issue list — no search.
    pub direct: i64,
    /// Issues that ran a provider search.
    pub search: i64,
    /// Why those issues searched, most frequent first.
    pub fallbacks: Vec<BatchFallbackCount>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchFallbackCount {
    pub reason: crate::metadata::direct_lookup::FallbackReason,
    pub count: i64,
}

/// Tally the per-source [`SourceLookup`] records children stored under
/// `coverage_lookups` (see [`crate::metadata::direct_lookup`]).
///
/// [`SourceLookup`]: crate::metadata::direct_lookup::SourceLookup
fn tally_lookups(runs: &[metadata_run::Model]) -> Vec<BatchLookupCount> {
    use crate::metadata::direct_lookup::{LookupPath, QUERY_KEY, SourceLookup};
    use crate::metadata::identifier::Source;
    let mut per: Vec<(Source, BatchLookupCount)> = Vec::new();
    for r in runs {
        let Some(list) = r.query.as_ref().and_then(|q| q.get(QUERY_KEY)) else {
            continue;
        };
        let Ok(recs) = serde_json::from_value::<Vec<SourceLookup>>(list.clone()) else {
            continue;
        };
        for rec in recs {
            let idx = match per.iter().position(|(s, _)| *s == rec.source) {
                Some(i) => i,
                None => {
                    per.push((
                        rec.source,
                        BatchLookupCount {
                            source: rec.source.as_str().to_owned(),
                            direct: 0,
                            search: 0,
                            fallbacks: Vec::new(),
                        },
                    ));
                    per.len() - 1
                }
            };
            let count = &mut per[idx].1;
            match rec.path {
                LookupPath::Direct => count.direct += 1,
                LookupPath::Search => {
                    count.search += 1;
                    if let Some(reason) = rec.fallback {
                        match count.fallbacks.iter_mut().find(|f| f.reason == reason) {
                            Some(f) => f.count += 1,
                            None => count
                                .fallbacks
                                .push(BatchFallbackCount { reason, count: 1 }),
                        }
                    }
                }
            }
        }
    }
    // Display order follows the coverage card (ComicVine, Metron, GCD).
    per.sort_by_key(|(s, _)| {
        crate::metadata::coverage::COVERAGE_SOURCES
            .iter()
            .position(|c| c == s)
            .unwrap_or(usize::MAX)
    });
    per.into_iter()
        .map(|(_, mut count)| {
            count.fallbacks.sort_by_key(|f| std::cmp::Reverse(f.count));
            count
        })
        .collect()
}

/// One child run in a batch, for the Review queue list.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchChildRow {
    pub run_id: Uuid,
    pub scope: String,
    pub scope_entity_id: Option<String>,
    /// Human label resolved from the run's stored query (series / issue name).
    pub label: Option<String>,
    pub status: String,
    /// `MatchOutcomeKind` string once searched; `None` while in flight.
    pub outcome_kind: Option<String>,
    pub applied: bool,
    /// Parent series slug, for opening the review dialog (or deep-linking) to
    /// the child's entity.
    pub series_slug: Option<String>,
    /// Issue slug for issue-scope children.
    pub issue_slug: Option<String>,
    /// Parent library id — the review dialog's scope requires it.
    pub library_id: Option<String>,
    /// Provider-complete search: per-provider state of this child's
    /// search (`answered` + candidate count / `quota` / `failed` /
    /// `pending`), so the queue can say whether a match covers every
    /// provider. Empty for runs that predate the bookkeeping.
    #[serde(default)]
    pub providers: Vec<crate::metadata::provider_status::ProviderStatus>,
}

/// Per-provider remaining budget for the batch's pacing warning.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ProviderBudget {
    pub source: String,
    pub remaining_hour: Option<u32>,
    pub remaining_day: Option<u32>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchStatusResp {
    pub batch_id: Uuid,
    pub scope: String,
    /// Derived from the child aggregate: `running` | `completed` |
    /// `partial_failed` | `awaiting_quota`.
    pub status: String,
    pub items_total: i32,
    pub created_at: String,
    pub aggregate: BatchAggregate,
    pub children: Vec<BatchChildRow>,
    pub budget: Vec<ProviderBudget>,
    /// `true` when `items_total` exceeds the smallest provider daily budget —
    /// the batch will span multiple windows (children park + auto-resume).
    pub exceeds_budget: bool,
    /// Earliest `resume_after` across parked children (RFC3339), for the
    /// "resumes ~HH:MM" hint.
    pub resume_eta: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchListRow {
    pub batch_id: Uuid,
    pub scope: String,
    /// `running` | `completed` | `partial_failed` | `awaiting_quota`,
    /// derived from the member runs (same rule as the batch detail).
    pub status: String,
    pub items_total: i32,
    pub created_at: String,
    /// When the last member run finished; `None` while any is unfinished.
    pub finished_at: Option<String>,
    /// Member runs still queued / searching / applying.
    pub in_flight: i64,
}

/// A batch's status from its member runs. `metadata_batch.status` is only
/// stamped `running` at creation and never updated, so every reader derives
/// it — the list and the detail must agree.
fn derive_batch_status(
    any_awaiting_quota: bool,
    any_unfinished: bool,
    any_failed: bool,
) -> &'static str {
    if any_awaiting_quota {
        "awaiting_quota"
    } else if any_unfinished {
        "running"
    } else if any_failed {
        "partial_failed"
    } else {
        "completed"
    }
}

/// Member-run tallies for a set of batches, one row per batch.
#[derive(Debug, sea_orm::FromQueryResult)]
struct BatchRunTallyRow {
    batch_id: Uuid,
    awaiting_quota: i64,
    unfinished: i64,
    failed: i64,
    last_finished_at: Option<chrono::DateTime<chrono::FixedOffset>>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchListResp {
    pub batches: Vec<BatchListRow>,
}

/// `needs_review` outcome discriminants.
fn is_needs_review(outcome_kind: &str) -> bool {
    matches!(
        outcome_kind,
        "multi_good" | "single_bad_cover" | "multi_bad_cover"
    )
}

/// Label a child run from its stored query JSON.
fn label_from_query(query: &Option<serde_json::Value>) -> Option<String> {
    let q = query.as_ref()?;
    match q.get("kind").and_then(|k| k.as_str()) {
        Some("series") => q.get("name").and_then(|n| n.as_str()).map(|n| n.to_owned()),
        Some("issue") => {
            let series = q.get("series_name").and_then(|n| n.as_str()).unwrap_or("?");
            let number = q
                .get("issue_number")
                .and_then(|n| n.as_str())
                .unwrap_or("?");
            Some(format!("{series} #{number}"))
        }
        _ => None,
    }
}

/// Per-provider remaining budget (reuses the provider `quota()` snapshot).
async fn provider_budgets(app: &AppState) -> Vec<ProviderBudget> {
    let providers = orchestrator::build_providers(&app.cfg(), app.jobs.redis.clone());
    let mut out = Vec::new();
    for p in providers {
        if let Ok(snap) = p.quota().await {
            out.push(ProviderBudget {
                source: p.id().as_str().to_owned(),
                remaining_hour: snap.remaining_hour,
                remaining_day: snap.remaining_day,
            });
        }
    }
    out
}

/// Can the caller view this batch? Admins see all; otherwise only its
/// creator. Batches are created and reviewed from admin surfaces, and a
/// batch's children name series and issues across the library, so a grant
/// on the library is not enough to read someone else's batch.
fn user_can_see_batch(user: &CurrentUser, batch: &metadata_batch::Model) -> bool {
    user.role == UserRole::Admin || batch.created_by == Some(user.id)
}

#[utoipa::path(
    operation_id = "metadata_batch_status",    get,
    path = "/metadata/batch/{batch_id}",
    params(("batch_id" = String, Path)),
    responses(
        (status = 200, body = BatchStatusResp),
        (status = 404, description = "batch not found"),
    )
)]
#[handler]
pub async fn batch_status(
    State(app): State<AppState>,
    user: CurrentUser,
    Path(batch_id): Path<Uuid>,
) -> Response {
    let batch = match metadata_batch::Entity::find_by_id(batch_id)
        .one(&app.db)
        .await
    {
        Ok(Some(b)) => b,
        Ok(None) => return error(StatusCode::NOT_FOUND, "not_found", "batch not found"),
        Err(e) => {
            tracing::error!(error = %e, "batch_status: lookup failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    // A batch the caller can't see answers like an unknown id.
    if !user_can_see_batch(&user, &batch) {
        return error(StatusCode::NOT_FOUND, "not_found", "batch not found");
    }

    let runs = metadata_run::Entity::find()
        .filter(metadata_run::Column::BatchId.eq(batch_id))
        .order_by_asc(metadata_run::Column::StartedAt)
        .all(&app.db)
        .await
        .unwrap_or_default();

    // Outcome map (run_id → outcome_kind) for searched children.
    let run_ids: Vec<Uuid> = runs.iter().map(|r| r.id).collect();
    let outcomes: std::collections::HashMap<Uuid, String> = if run_ids.is_empty() {
        std::collections::HashMap::new()
    } else {
        metadata_match_outcome::Entity::find()
            .filter(metadata_match_outcome::Column::RunId.is_in(run_ids))
            .all(&app.db)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|o| (o.run_id, o.outcome_kind))
            .collect()
    };

    // Resolve slugs for deep-linking each child to its entity page. Two
    // batched lookups: series ids → slug, issue ids → (slug, series slug).
    let series_scope_ids: Vec<Uuid> = runs
        .iter()
        .filter(|r| r.scope == orchestrator::scope::SERIES)
        .filter_map(|r| {
            r.scope_entity_id
                .as_deref()
                .and_then(|s| Uuid::parse_str(s).ok())
        })
        .collect();
    let issue_scope_ids: Vec<String> = runs
        .iter()
        .filter(|r| r.scope == orchestrator::scope::ISSUE)
        .filter_map(|r| r.scope_entity_id.clone())
        .collect();
    // series id → (slug, library_id)
    let mut series_meta: std::collections::HashMap<String, (String, String)> =
        series::Entity::find()
            .filter(series::Column::Id.is_in(series_scope_ids.clone()))
            .all(&app.db)
            .await
            .unwrap_or_default()
            .into_iter()
            .map(|s| (s.id.to_string(), (s.slug, s.library_id.to_string())))
            .collect();
    // issue id → (issue slug, parent series id)
    let issue_rows = issue::Entity::find()
        .filter(issue::Column::Id.is_in(issue_scope_ids))
        .all(&app.db)
        .await
        .unwrap_or_default();
    // Backfill any parent-series meta not already loaded.
    let extra_series: Vec<Uuid> = issue_rows
        .iter()
        .map(|i| i.series_id)
        .filter(|id| !series_meta.contains_key(&id.to_string()))
        .collect();
    if !extra_series.is_empty() {
        for s in series::Entity::find()
            .filter(series::Column::Id.is_in(extra_series))
            .all(&app.db)
            .await
            .unwrap_or_default()
        {
            series_meta.insert(s.id.to_string(), (s.slug, s.library_id.to_string()));
        }
    }
    let issue_slugs: std::collections::HashMap<String, (String, String)> = issue_rows
        .into_iter()
        .map(|i| (i.id, (i.slug, i.series_id.to_string())))
        .collect();

    let mut agg = BatchAggregate::default();
    let mut children = Vec::with_capacity(runs.len());
    let mut resume_eta: Option<chrono::DateTime<chrono::FixedOffset>> = None;
    let mut any_failed = false;
    let mut any_unfinished = false;
    for r in &runs {
        let outcome = outcomes.get(&r.id).cloned();
        // A writeback apply counts itself applied when it queues the
        // rewrite; a run the rewrite job then marked `failed` did not land.
        let applied = r.items_applied > 0 && r.status != orchestrator::status::FAILED;
        match r.status.as_str() {
            "awaiting_quota" => {
                agg.awaiting_quota += 1;
                if let Some(ra) = r.resume_after {
                    resume_eta = Some(resume_eta.map_or(ra, |cur| cur.min(ra)));
                }
            }
            "failed" => {
                agg.failed += 1;
                any_failed = true;
            }
            "completed" => {}
            // Closed by an admin (queue cleared / batch cancelled): terminal,
            // nothing in flight.
            "cancelled" => {}
            _ => {
                agg.in_flight += 1;
                any_unfinished = true;
            }
        }
        let providers =
            crate::metadata::provider_status::parse(r.provider_status.as_ref()).unwrap_or_default();
        if outcome.is_some() || r.status == "completed" {
            agg.searched += 1;
            if !providers.is_empty() && !crate::metadata::provider_status::all_answered(&providers)
            {
                agg.partial += 1;
            }
        }
        match outcome.as_deref() {
            Some("single_good") => agg.strong += 1,
            Some("no_match") => agg.no_match += 1,
            Some(k) if is_needs_review(k) => agg.needs_review += 1,
            _ => {}
        }
        if applied {
            agg.applied += 1;
        }
        let (series_slug, issue_slug, library_id) = match r.scope.as_str() {
            "series" => match r
                .scope_entity_id
                .as_ref()
                .and_then(|id| series_meta.get(id))
            {
                Some((slug, lib)) => (Some(slug.clone()), None, Some(lib.clone())),
                None => (None, None, None),
            },
            "issue" => match r
                .scope_entity_id
                .as_ref()
                .and_then(|id| issue_slugs.get(id))
            {
                Some((islug, sid)) => match series_meta.get(sid) {
                    Some((slug, lib)) => {
                        (Some(slug.clone()), Some(islug.clone()), Some(lib.clone()))
                    }
                    None => (None, Some(islug.clone()), None),
                },
                None => (None, None, None),
            },
            _ => (None, None, None),
        };
        children.push(BatchChildRow {
            run_id: r.id,
            scope: r.scope.clone(),
            scope_entity_id: r.scope_entity_id.clone(),
            label: label_from_query(&r.query),
            status: r.status.clone(),
            outcome_kind: outcome,
            applied,
            series_slug,
            issue_slug,
            library_id,
            providers: if user.role == UserRole::Admin {
                providers
            } else {
                provider_status_for_reader(providers)
            },
        });
    }

    agg.lookups = tally_lookups(&runs);

    let status = derive_batch_status(agg.awaiting_quota > 0, any_unfinished, any_failed);

    let budget = provider_budgets(&app).await;
    let min_day = budget.iter().filter_map(|b| b.remaining_day).min();
    let exceeds_budget = matches!(min_day, Some(d) if (batch.items_total as u32) > d);

    Json(BatchStatusResp {
        batch_id,
        scope: batch.scope.clone(),
        status: status.to_owned(),
        items_total: batch.items_total,
        created_at: batch.created_at.to_rfc3339(),
        aggregate: agg,
        children,
        budget,
        exceeds_budget,
        resume_eta: resume_eta.map(|t| t.to_rfc3339()),
    })
    .into_response()
}

#[utoipa::path(
    operation_id = "metadata_list_batches",    get,
    path = "/metadata/batches",
    responses(
        (status = 200, body = BatchListResp),
    )
)]
#[handler]
pub async fn list_batches(State(app): State<AppState>, user: CurrentUser) -> Response {
    // Admins see every batch; others only the ones they triggered.
    let mut q = metadata_batch::Entity::find();
    if user.role != UserRole::Admin {
        q = q.filter(metadata_batch::Column::CreatedBy.eq(user.id));
    }
    let rows = q
        .order_by_desc(metadata_batch::Column::CreatedAt)
        .limit(50)
        .all(&app.db)
        .await
        .unwrap_or_default();
    // One grouped pass over the member runs of the listed batches.
    let ids: Vec<Uuid> = rows.iter().map(|b| b.id).collect();
    let tallies: std::collections::HashMap<Uuid, BatchRunTallyRow> = if ids.is_empty() {
        Default::default()
    } else {
        use sea_orm::FromQueryResult;
        BatchRunTallyRow::find_by_statement(sea_orm::Statement::from_sql_and_values(
            app.db.get_database_backend(),
            r#"
            SELECT batch_id,
                   COUNT(*) FILTER (WHERE status = 'awaiting_quota')::BIGINT AS awaiting_quota,
                   COUNT(*) FILTER (
                       WHERE status NOT IN ('completed', 'failed', 'cancelled', 'awaiting_quota')
                   )::BIGINT AS unfinished,
                   COUNT(*) FILTER (WHERE status = 'failed')::BIGINT AS failed,
                   MAX(finished_at) AS last_finished_at
              FROM metadata_run
             WHERE batch_id = ANY($1)
             GROUP BY batch_id
            "#,
            [ids.into()],
        ))
        .all(&app.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|t| (t.batch_id, t))
        .collect()
    };
    Json(BatchListResp {
        batches: rows
            .into_iter()
            .map(|b| {
                let t = tallies.get(&b.id);
                let unfinished = t.map_or(0, |t| t.unfinished);
                let awaiting = t.map_or(0, |t| t.awaiting_quota);
                let status = derive_batch_status(
                    awaiting > 0,
                    unfinished > 0,
                    t.is_some_and(|t| t.failed > 0),
                );
                BatchListRow {
                    batch_id: b.id,
                    scope: b.scope,
                    status: status.to_owned(),
                    items_total: b.items_total,
                    created_at: b.created_at.to_rfc3339(),
                    finished_at: (unfinished == 0 && awaiting == 0)
                        .then(|| t.and_then(|t| t.last_finished_at))
                        .flatten()
                        .map(|d| d.to_rfc3339()),
                    in_flight: unfinished,
                }
            })
            .collect(),
    })
    .into_response()
}

// ───────── bulk-accept (refine-bulk-metadata M4) ─────────

/// A specific candidate to apply.
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RunOrdinal {
    pub run_id: Uuid,
    pub ordinal: i32,
}

/// Which batch children to apply.
#[derive(Copy, Clone, Debug, Deserialize, Serialize, utoipa::ToSchema)]
#[serde(rename_all = "snake_case")]
pub enum BatchApplyFilter {
    /// Every child with a `single_good` outcome whose top high candidate
    /// isn't applied yet — single-candidate apply (the "Accept all strong").
    AllStrong,
    /// The explicit `run_ordinals` list the operator curated.
    Ordinals,
    /// Every **needs-review** child (`multi_good` / `single_bad_cover` /
    /// `multi_bad_cover`), each applied via the multi-provider composite
    /// "most-complete" merge (bulk "Fill missing / Replace all"). Optionally
    /// restricted to `run_ids`.
    AllNeedsReview,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct BatchApplyReq {
    pub filter: BatchApplyFilter,
    #[serde(default)]
    pub run_ordinals: Option<Vec<RunOrdinal>>,
    /// Restrict `all_needs_review` to these runs (the "Selected" subset).
    /// Absent ⇒ every needs-review child in the batch ("All").
    #[serde(default)]
    pub run_ids: Option<Vec<Uuid>>,
    #[serde(default = "default_fill_missing")]
    pub mode: ApplyMode,
    #[serde(default = "default_true")]
    pub apply_cover: bool,
    #[serde(default = "default_when_missing")]
    pub cover_overwrite_policy: ApplyCoverPolicy,
    #[serde(default)]
    pub override_user_edits: bool,
    #[serde(default)]
    pub selected_fields: Option<Vec<String>>,
}

impl OverridesUserEdits for BatchApplyReq {
    fn override_user_edits(&self) -> bool {
        self.override_user_edits
    }
}

/// One resolved apply target inside a batch. Single-candidate (strong /
/// curated ordinals) vs composite (needs-review multi-provider merge).
enum ApplyTarget {
    Single { run_id: Uuid, ordinal: i32 },
    Composite { run_id: Uuid, included: Vec<i32> },
}

impl ApplyTarget {
    fn run_id(&self) -> Uuid {
        match self {
            ApplyTarget::Single { run_id, .. } | ApplyTarget::Composite { run_id, .. } => *run_id,
        }
    }
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BatchApplyResp {
    pub enqueued: usize,
    pub skipped_already_applied: usize,
    pub skipped_not_eligible: usize,
    /// Targets beyond the per-request cap; re-trigger to apply the rest.
    pub remainder: usize,
}

/// `POST /metadata/batch/{batch_id}/apply` — accept many reviewed candidates
/// at once. Loops the existing per-entity `ApplySeriesJob`/`ApplyIssueJob`
/// push (decision matrix, apply mutex, writeback dispatch, audit all
/// unchanged); only the fan-out is new.
///
/// `all_strong` / `ordinals` enqueue single-candidate applies. `all_needs_review`
/// enqueues one **composite** apply per needs-review run (best candidate per
/// provider merged "most-complete", covers preferring ComicVine) — the bulk
/// "Fill missing / Replace all" path. The per-request cap + `remainder` then
/// count runs; re-trigger to drain the rest.
#[utoipa::path(
    operation_id = "metadata_batch_apply",    post,
    path = "/metadata/batch/{batch_id}/apply",
    params(("batch_id" = String, Path)),
    request_body = BatchApplyReq,
    responses(
        (status = 202, body = BatchApplyResp),
        (status = 403, description = "admin only"),
        (status = 404, description = "batch not found"),
    )
)]
#[handler]
pub async fn batch_apply(
    State(app): State<AppState>,
    // E16: admin-only. Each queued apply job records its own
    // `admin.{series,issue}.metadata_apply*` row; the handler records one
    // `admin.metadata_batch.apply` summary row for the bulk action.
    RequireAdmin(user): RequireAdmin,
    Extension(ctx): Extension<RequestContext>,
    Path(batch_id): Path<Uuid>,
    // SE-3 (WP-6.3): `override_user_edits` is admin-gated by the extractor.
    AdminGatedOverride(req): AdminGatedOverride<BatchApplyReq>,
) -> Response {
    use apalis::prelude::TaskSink;

    match metadata_batch::Entity::find_by_id(batch_id)
        .one(&app.db)
        .await
    {
        Ok(Some(_)) => {}
        Ok(None) => return error(StatusCode::NOT_FOUND, "not_found", "batch not found"),
        Err(e) => {
            tracing::error!(error = %e, "batch_apply: lookup failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    }
    let filter = req.filter;

    // Child runs of this batch, keyed by id.
    let runs: std::collections::HashMap<Uuid, metadata_run::Model> = metadata_run::Entity::find()
        .filter(metadata_run::Column::BatchId.eq(batch_id))
        .all(&app.db)
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|r| (r.id, r))
        .collect();
    let run_ids: Vec<Uuid> = runs.keys().copied().collect();

    // All candidates for these runs (ordinal, bucket, applied) per run.
    let mut cands_by_run: std::collections::HashMap<
        Uuid,
        Vec<entity::metadata_run_candidate::Model>,
    > = std::collections::HashMap::new();
    if !run_ids.is_empty() {
        let cands = entity::metadata_run_candidate::Entity::find()
            .filter(entity::metadata_run_candidate::Column::RunId.is_in(run_ids.clone()))
            .order_by_asc(entity::metadata_run_candidate::Column::Ordinal)
            .all(&app.db)
            .await
            .unwrap_or_default();
        for c in cands {
            cands_by_run.entry(c.run_id).or_default().push(c);
        }
    }

    // Resolve the apply-target set (single-candidate or composite per run).
    let mut targets: Vec<ApplyTarget> = Vec::new();
    let mut skipped_already_applied = 0usize;
    let mut skipped_not_eligible = 0usize;

    match req.filter {
        BatchApplyFilter::AllStrong => {
            // single_good children → their top unapplied high candidate.
            let strong: std::collections::HashSet<Uuid> = metadata_match_outcome::Entity::find()
                .filter(metadata_match_outcome::Column::RunId.is_in(run_ids.clone()))
                .filter(metadata_match_outcome::Column::OutcomeKind.eq("single_good"))
                .all(&app.db)
                .await
                .unwrap_or_default()
                .into_iter()
                .map(|o| o.run_id)
                .collect();
            for run_id in strong {
                let Some(cands) = cands_by_run.get(&run_id) else {
                    skipped_not_eligible += 1;
                    continue;
                };
                match cands
                    .iter()
                    .find(|c| c.bucket == "high" && c.applied_at.is_none())
                {
                    Some(c) => targets.push(ApplyTarget::Single {
                        run_id,
                        ordinal: c.ordinal,
                    }),
                    None => skipped_already_applied += 1,
                }
            }
        }
        BatchApplyFilter::Ordinals => {
            for ro in req.run_ordinals.unwrap_or_default() {
                if !runs.contains_key(&ro.run_id) {
                    skipped_not_eligible += 1;
                    continue;
                }
                match cands_by_run
                    .get(&ro.run_id)
                    .and_then(|cs| cs.iter().find(|c| c.ordinal == ro.ordinal))
                {
                    Some(c) if c.applied_at.is_some() => skipped_already_applied += 1,
                    Some(_) => targets.push(ApplyTarget::Single {
                        run_id: ro.run_id,
                        ordinal: ro.ordinal,
                    }),
                    None => skipped_not_eligible += 1,
                }
            }
        }
        BatchApplyFilter::AllNeedsReview => {
            // Needs-review children → one composite apply per run, seeded
            // with the best-ranked candidate from each provider that matched.
            // Optionally restricted to the operator's selected `run_ids`.
            let restrict: Option<std::collections::HashSet<Uuid>> =
                req.run_ids.clone().map(|v| v.into_iter().collect());
            let review_runs: Vec<Uuid> = metadata_match_outcome::Entity::find()
                .filter(metadata_match_outcome::Column::RunId.is_in(run_ids.clone()))
                .all(&app.db)
                .await
                .unwrap_or_default()
                .into_iter()
                .filter(|o| is_needs_review(&o.outcome_kind))
                .map(|o| o.run_id)
                .filter(|rid| restrict.as_ref().is_none_or(|set| set.contains(rid)))
                .collect();
            for run_id in review_runs {
                let Some(cands) = cands_by_run.get(&run_id) else {
                    skipped_not_eligible += 1;
                    continue;
                };
                // Skip a run only when it has zero unapplied candidates.
                if cands.iter().all(|c| c.applied_at.is_some()) {
                    skipped_already_applied += 1;
                    continue;
                }
                let included = crate::metadata::composite::default_best_per_provider(cands);
                if included.is_empty() {
                    skipped_not_eligible += 1;
                    continue;
                }
                targets.push(ApplyTarget::Composite { run_id, included });
            }
        }
    }

    // Cap per request; surface the remainder so the caller re-triggers.
    let cap = refresh::REFRESH_BATCH_CAP;
    let remainder = targets.len().saturating_sub(cap);
    targets.truncate(cap);

    let selected: Option<std::collections::HashSet<String>> = req
        .selected_fields
        .clone()
        .map(std::collections::HashSet::from_iter);
    // Composite (needs-review) covers are server-derived from the mode so the
    // one-click bulk action is consistent: Fill missing only fills an absent
    // cover; Replace all overwrites it. Single-candidate paths keep the
    // operator's `cover_overwrite_policy`.
    let composite_cover_policy = match req.mode {
        ApplyMode::FillMissing => metadata_apply::CoverPolicy::WhenMissing,
        ApplyMode::ReplaceAll => metadata_apply::CoverPolicy::Always,
    };
    let mut enqueued = 0usize;
    for target in targets {
        let run_id = target.run_id();
        let Some(run) = runs.get(&run_id) else {
            continue;
        };
        let Some(entity_id) = run.scope_entity_id.as_deref() else {
            skipped_not_eligible += 1;
            continue;
        };
        // Per-target apply shape: single-candidate vs composite merge.
        let (ordinal, composite, cover_policy) = match &target {
            ApplyTarget::Single { ordinal, .. } => {
                (*ordinal, None, req.cover_overwrite_policy.into())
            }
            ApplyTarget::Composite { included, .. } => (
                included.first().copied().unwrap_or(0),
                Some(metadata_apply::CompositeSpec {
                    included: included.clone(),
                    preferred_cover_provider: Some(crate::metadata::identifier::Source::ComicVine),
                }),
                composite_cover_policy,
            ),
        };
        let pushed = if run.scope == orchestrator::scope::SERIES {
            let Ok(series_id) = Uuid::parse_str(entity_id) else {
                skipped_not_eligible += 1;
                continue;
            };
            let mut storage = app.jobs.metadata_apply_series_storage.clone();
            storage
                .push(metadata_apply::ApplySeriesJob {
                    run_id,
                    ordinal,
                    series_id,
                    mode: req.mode,
                    apply_cover: req.apply_cover,
                    cover_overwrite_policy: cover_policy,
                    override_user_edits: req.override_user_edits,
                    actor_id: Some(user.id),
                    actor_ip: ctx.ip_string(),
                    actor_ua: ctx.user_agent.clone(),
                    selected_fields: selected.clone(),
                    override_external_id_sources: std::collections::HashSet::new(),
                    is_auto: false,
                    composite: composite.clone(),
                    bulk: true,
                    attempt: 0,
                })
                .await
                .is_ok()
        } else {
            let mut storage = app.jobs.metadata_apply_issue_storage.clone();
            storage
                .push(metadata_apply::ApplyIssueJob {
                    run_id,
                    ordinal,
                    issue_id: entity_id.to_owned(),
                    mode: req.mode,
                    apply_cover: req.apply_cover,
                    cover_overwrite_policy: cover_policy,
                    override_user_edits: req.override_user_edits,
                    actor_id: Some(user.id),
                    actor_ip: ctx.ip_string(),
                    actor_ua: ctx.user_agent.clone(),
                    selected_fields: selected.clone(),
                    override_external_id_sources: std::collections::HashSet::new(),
                    is_auto: false,
                    composite,
                    attempt: 0,
                })
                .await
                .is_ok()
        };
        if pushed {
            enqueued += 1;
        } else {
            skipped_not_eligible += 1;
        }
    }

    crate::audit::record(
        &app.db,
        crate::audit::AuditEntry {
            actor_id: user.id,
            // The per-target job rows carry the `_force` split; this
            // summary keeps one action and the flag in the payload.
            action: "admin.metadata_batch.apply",
            target_type: Some("metadata_batch"),
            target_id: Some(batch_id.to_string()),
            payload: serde_json::json!({
                "filter": filter,
                "mode": req.mode,
                "override_user_edits": req.override_user_edits,
                "enqueued": enqueued,
                "skipped_already_applied": skipped_already_applied,
                "skipped_not_eligible": skipped_not_eligible,
                "remainder": remainder,
            }),
            ip: ctx.ip_string(),
            user_agent: ctx.user_agent.clone(),
        },
    )
    .await;

    (
        StatusCode::ACCEPTED,
        Json(BatchApplyResp {
            enqueued,
            skipped_already_applied,
            skipped_not_eligible,
            remainder,
        }),
    )
        .into_response()
}

/// [`find_series_issue`] for the per-issue reader routes: a series or
/// issue the caller can't see (outside the grant or above the cap), or a
/// series soft-removed for a non-admin, answers the same 404 as an unknown
/// slug. A soft-removed issue in a live series still answers.
async fn visible_series_issue(
    app: &AppState,
    user: &CurrentUser,
    series_slug: &str,
    issue_slug: &str,
) -> Result<(series::Model, issue::Model), Response> {
    let not_found = || error(StatusCode::NOT_FOUND, "issue.not_found", "issue not found");
    let Some((s, i)) = find_series_issue(app, series_slug, issue_slug).await else {
        return Err(not_found());
    };
    let acl = crate::library::access::for_library(app, user, s.library_id).await;
    if !crate::library::access::issue_page_allowed(app, &acl, user, &s, &i).await {
        return Err(not_found());
    }
    Ok((s, i))
}

async fn find_series_issue(
    app: &AppState,
    series_slug: &str,
    issue_slug: &str,
) -> Option<(series::Model, issue::Model)> {
    let s = crate::api::series::find_by_slug(&app.db, series_slug)
        .await
        .ok()?;
    let i = issue::Entity::find()
        .filter(issue::Column::SeriesId.eq(s.id))
        .filter(issue::Column::Slug.eq(issue_slug))
        .one(&app.db)
        .await
        .ok()
        .flatten()?;
    Some((s, i))
}

async fn latest_run_for_scope(
    app: &AppState,
    scope: &str,
    entity_id: &str,
) -> Option<metadata_run::Model> {
    metadata_run::Entity::find()
        .filter(metadata_run::Column::Scope.eq(scope))
        .filter(metadata_run::Column::ScopeEntityId.eq(entity_id))
        .order_by_desc(metadata_run::Column::StartedAt)
        .one(&app.db)
        .await
        .ok()
        .flatten()
}

/// What a non-admin reads in place of a failed run's `error_summary`. The
/// stored summary is the job's own error text, which is server detail;
/// a reader only needs to know that the last update failed.
pub const READER_RUN_ERROR: &str = "The last metadata update failed";

/// The reader view of a run's per-provider status: the state and counts
/// stay, the provider's raw error text is for admins.
fn provider_status_for_reader(
    mut statuses: Vec<crate::metadata::provider_status::ProviderStatus>,
) -> Vec<crate::metadata::provider_status::ProviderStatus> {
    for s in &mut statuses {
        s.error = None;
    }
    statuses
}

async fn build_candidates_resp(
    app: &AppState,
    user: &CurrentUser,
    run: metadata_run::Model,
) -> CandidatesResp {
    let is_admin = user.role == UserRole::Admin;
    let rows = orchestrator::fetch_candidates(&app.db, run.id)
        .await
        .unwrap_or_default();

    // M8: derive the outcome classification once the run is finished.
    // While the run is still in `queued` / `searching` we emit
    // `None` so the dialog renders its in-flight state instead of
    // a misleading "no match" snapshot.
    let match_outcome = if run.status == orchestrator::status::COMPLETED {
        Some(build_match_outcome_view(&rows))
    } else {
        None
    };

    let candidates = rows
        .into_iter()
        .map(|r| CandidateView {
            source: r.source,
            external_id: r.external_id,
            bucket: r.bucket,
            score: r.score,
            score_breakdown: r.score_breakdown,
            candidate: r.candidate,
        })
        .collect();
    let quota = build_quota_state(app, &run).await;
    let query = SearchQueryView::from_stored(&run.query);
    let provider_status =
        crate::metadata::provider_status::parse(run.provider_status.as_ref()).unwrap_or_default();
    let (error_summary, provider_status) = if is_admin {
        (run.error_summary, provider_status)
    } else {
        (
            run.error_summary.map(|_| READER_RUN_ERROR.to_owned()),
            provider_status_for_reader(provider_status),
        )
    };
    CandidatesResp {
        run_id: run.id,
        status: run.status,
        providers: run.providers,
        provider_status,
        started_at: run.started_at.to_rfc3339(),
        finished_at: run.finished_at.map(|t| t.to_rfc3339()),
        items_total: run.items_total,
        items_matched_high: run.items_matched_high,
        items_matched_medium: run.items_matched_medium,
        items_matched_low: run.items_matched_low,
        error_summary,
        candidates,
        match_outcome,
        quota,
        query,
    }
}

/// Live provider-quota snapshot for the dialog (audit B13). Built only once
/// the run has finalized — while it's still `queued`/`searching` the dialog
/// shows a spinner and doesn't need budget numbers, so we skip the per-poll
/// Redis bucket reads. `retry_at` mirrors a quota-parked run's `resume_after`
/// so the dialog can say "retries in ~12m" instead of "try again shortly".
async fn build_quota_state(app: &AppState, run: &metadata_run::Model) -> Option<QuotaStateView> {
    let finalized = matches!(
        run.status.as_str(),
        orchestrator::status::COMPLETED
            | orchestrator::status::FAILED
            | orchestrator::status::AWAITING_QUOTA
    );
    if !finalized {
        return None;
    }

    let providers = orchestrator::build_providers(&app.cfg(), app.jobs.redis.clone());
    let mut views = Vec::with_capacity(providers.len());
    for p in &providers {
        let budget = crate::metadata::budget::for_provider(&app.jobs.redis, p.id()).await;
        match p.quota().await {
            Ok(snap) => views.push(ProviderQuotaView {
                provider: snap.provider.as_str().to_owned(),
                remaining_hour: snap.remaining_hour,
                remaining_day: snap.remaining_day,
                seconds_until_reset: snap.seconds_until_reset,
                budget,
            }),
            // A Redis hiccup shouldn't drop the provider — report it with
            // no numbers so the dialog still knows it's configured.
            Err(_) => views.push(ProviderQuotaView {
                provider: p.id().as_str().to_owned(),
                remaining_hour: None,
                remaining_day: None,
                seconds_until_reset: None,
                budget,
            }),
        }
    }

    let retry_after_seconds = if run.status == orchestrator::status::AWAITING_QUOTA {
        run.resume_after
            .map(|t| (t.timestamp() - chrono::Utc::now().timestamp()).max(0) as u64)
    } else {
        None
    };

    // Nothing to surface when no provider is configured and nothing is
    // parked — the unconfigured case is already reported by the search's
    // `metadata.no_providers` error.
    if views.is_empty() && retry_after_seconds.is_none() {
        return None;
    }
    Some(QuotaStateView {
        providers: views,
        retry_after_seconds,
    })
}

/// Classify the run's ranked-candidate list into a [`MatchOutcomeView`].
/// Reads `top_hamming` + `matched_via_alternate` from the per-row
/// `score_breakdown` JSON (populated by the orchestrator in M4 + M5).
///
/// Matching-accuracy-1.0 M8.
fn build_match_outcome_view(rows: &[entity::metadata_run_candidate::Model]) -> MatchOutcomeView {
    let kind = match (rows.len(), rows.first().map(|r| r.bucket.as_str())) {
        (0, _) => "no_match",
        (1, Some("high")) => "single_good",
        (1, _) => "single_bad_cover",
        (_, Some("high")) => "multi_good",
        _ => "multi_bad_cover",
    };
    let top_row = rows.first();
    let top_hamming = top_row
        .and_then(|r| r.score_breakdown.get("cover_hamming"))
        .and_then(|v| v.as_u64())
        .map(|n| n as u32);
    let matched_via_alternate = top_row
        .and_then(|r| r.score_breakdown.get("matched_via_alternate"))
        .and_then(|v| v.as_bool())
        .unwrap_or(false);
    MatchOutcomeView {
        kind: kind.to_owned(),
        top_hamming,
        matched_via_alternate,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The apply handlers are `RequireAdmin` since E16, so the reader-facing
    /// tests can no longer tell the force-flag gate from the handler gate.
    /// Pin what `AdminGatedOverride` treats as an override instead.
    #[test]
    fn override_flag_covers_force_and_external_id_overrides() {
        let run = Uuid::now_v7();
        let apply =
            |body: serde_json::Value| -> ApplyRequest { serde_json::from_value(body).unwrap() };
        assert!(!apply(serde_json::json!({"run_id": run, "ordinal": 0})).override_user_edits());
        assert!(
            apply(serde_json::json!({"run_id": run, "ordinal": 0, "override_user_edits": true}))
                .override_user_edits()
        );
        assert!(
            apply(serde_json::json!({
                "run_id": run, "ordinal": 0, "override_external_id_sources": ["comicvine"],
            }))
            .override_user_edits()
        );
        let composite: CompositeApplyRequest = serde_json::from_value(serde_json::json!({
            "run_id": run, "field_sources": [], "included": [0],
            "override_external_id_sources": ["metron"],
        }))
        .unwrap();
        assert!(composite.override_user_edits());
        let batch: BatchApplyReq = serde_json::from_value(serde_json::json!({
            "filter": "all_strong", "override_user_edits": true,
        }))
        .unwrap();
        assert!(batch.override_user_edits());
    }
}
