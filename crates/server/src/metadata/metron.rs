//! Metron API client (`metron.cloud/api/`).
//!
//! Auth: an API token (`Authorization: Bearer <token>`, generated in the
//! account page's *API Tokens* section) is preferred; HTTP Basic with
//! the account's username + password is the fallback and is on a
//! phased deprecation path upstream (blog post "Introducing Token-Based
//! API Authentication", 2026-07-26). [`MetronAuth::from_config`] picks.
//! Rate: 20 req/min (burst) + 5,000 req/day (sustained) per account
//! since the March 2026 limit change; supporters get a higher sustained
//! limit, which is why the client also records the
//! `X-RateLimit-*` headers the API returns on every response
//! ([`crate::metadata::budget`]). The local buckets gate every outbound
//! call — exhaustion of *either* denies.
//! HTTP resilience (connect timeout, bounded retry on 5xx/transport,
//! body cap, `Retry-After`) is shared with ComicVine via
//! [`crate::metadata::http`]. Detail endpoints support
//! `Last-Modified` / `If-Modified-Since` (and ETags where the API sends
//! one); `fetch_*_conditional` re-validates a cached row for free
//! instead of re-downloading it.
//! License: CC-BY-NC-SA 4.0 (attribution required, non-commercial,
//! share-alike on derivatives — we never re-expose Metron data through
//! a public API).
//!
//! Endpoints we use:
//! - `GET /api/series/?name=...` — series search.
//! - `GET /api/series/{id}/` — series detail.
//! - `GET /api/series/?cv_id=...` / `?gcd_id=...` — cross-reference lookup
//!   (provider range detection, [`crate::metadata::series_link`]).
//! - `GET /api/issue/?series_id=...&number=...` — issue search.
//! - `GET /api/issue/{id}/` — issue detail.
//! - `GET /api/issue/?cv_id=...` / `?gcd_id=...` — issue cross-reference:
//!   the Metron series holding a ComicVine / GCD issue (coverage's
//!   uncovered-issue pass, [`crate::metadata::coverage`]).
//!
//! Response envelope (paged endpoints):
//! ```text
//! { count, next, previous, results: [...] }
//! ```
//! Detail endpoints return the entity object directly (no envelope).
//!
//! ## Cross-source IDs
//!
//! Metron stores native CV / GCD / Marvel / LoCG references on series +
//! issue rows (`cv_id`, `gcd_id`, `marvel_id`, `locg_id`). When a Metron
//! fetch returns these, the client populates corresponding `Identifier`
//! rows in `GenericMetadata.identifiers` so a single Metron call seeds
//! the `external_ids` table across every linked source for free — one
//! of the main reasons Metron is the preferred provider in the priority
//! list.

use crate::config::Config;
use crate::metadata::budget;
use crate::metadata::cache::{self, Validators};
use crate::metadata::http;
use crate::metadata::identifier::{Identifier, Source};
use crate::metadata::matcher::canonical_issue_number;
use crate::metadata::provider::{
    ConditionalFetch, CreditCandidate, CrossRefSeries, EntityCandidate, GenericMetadata,
    IssueCandidate, IssueListOpts, IssueQuery, MetadataProvider, ProviderError, ProviderIssue,
    ProviderResult, ProviderSeriesIssues, ProviderSeriesRef, QuotaSnapshot, ReprintCandidate,
    SeriesCandidate, SeriesQuery, VariantCoverCandidate,
};
use crate::metadata::rate_limit::{self, BucketDef, Reservation};
use async_trait::async_trait;
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use chrono::{DateTime, NaiveDate, Utc};
use redis::aio::ConnectionManager;
use reqwest::header::{ACCEPT, AUTHORIZATION, IF_MODIFIED_SINCE, IF_NONE_MATCH};
use sea_orm::DatabaseConnection;
use serde::Deserialize;
use std::collections::HashSet;
use std::sync::Arc;
use std::time::{Duration, Instant};

const USER_AGENT: &str = crate::build_info::USER_AGENT_METADATA;

const DEFAULT_BASE_URL: &str = "https://metron.cloud";

const DEFAULT_TIMEOUT: Duration = Duration::from_secs(30);

/// Wall-clock budget for one logical API call *including* retries. The
/// per-attempt timeout is 30 s; this stops a flapping upstream from
/// holding a search worker for four full attempts plus backoff.
const REQUEST_DEADLINE: Duration = Duration::from_secs(75);

/// How the client authenticates to Metron. Token is preferred (the
/// upstream is deprecating Basic in phases); Basic stays as the
/// fallback for accounts that haven't minted a token yet.
#[derive(Clone, Debug)]
pub enum MetronAuth {
    /// `Authorization: Bearer <token>` — verified against Metron's
    /// `api/README.md` + `tests/api/test_token_authentication.py`.
    Token(String),
    /// `Authorization: Basic base64(username:password)`.
    Basic { username: String, password: String },
}

impl MetronAuth {
    /// Pick the credential the operator configured: token when set,
    /// else username + password when both are set, else `None`
    /// (provider unconfigured). Every value is trimmed — a pasted token
    /// commonly drags a trailing newline that Metron rejects with 401.
    pub fn from_config(cfg: &Config) -> Option<Self> {
        if let Some(token) = cfg
            .metron_api_token
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            return Some(MetronAuth::Token(token.to_owned()));
        }
        let username = cfg
            .metron_username
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        let password = cfg
            .metron_password
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())?;
        Some(MetronAuth::Basic {
            username: username.to_owned(),
            password: password.to_owned(),
        })
    }

    pub fn is_token(&self) -> bool {
        matches!(self, MetronAuth::Token(_))
    }

    fn header_value(&self) -> String {
        match self {
            MetronAuth::Token(token) => format!("Bearer {}", token.trim()),
            MetronAuth::Basic { username, password } => {
                // Defense-in-depth trim — same paste-leak fix as the CV
                // client. Whitespace inside HTTP Basic credentials is
                // base64-encoded straight through and Metron rejects
                // with 401.
                let creds = B64.encode(format!("{}:{}", username.trim(), password.trim()));
                format!("Basic {creds}")
            }
        }
    }
}

#[derive(Clone)]
pub struct MetronClient {
    inner: Arc<Inner>,
}

struct Inner {
    auth_header: String,
    base_url: String,
    http: reqwest::Client,
    redis: ConnectionManager,
    min_bucket: BucketDef,
    day_bucket: BucketDef,
}

impl MetronClient {
    /// Basic-auth constructor — kept for the many call sites + tests
    /// that predate token auth. Prefer [`MetronClient::from_config`].
    pub fn new(username: &str, password: &str, redis: ConnectionManager) -> Self {
        Self::with_base_url(username, password, DEFAULT_BASE_URL.to_owned(), redis)
    }

    pub fn with_base_url(
        username: &str,
        password: &str,
        base_url: String,
        redis: ConnectionManager,
    ) -> Self {
        Self::with_auth(
            MetronAuth::Basic {
                username: username.to_owned(),
                password: password.to_owned(),
            },
            base_url,
            redis,
        )
    }

    /// Build from the runtime config, preferring the API token. `None`
    /// when no usable credential is set (the caller treats the provider
    /// as unconfigured). Doesn't consult `metron_enabled` — that gate
    /// belongs to the caller so the admin "Test" button can exercise a
    /// disabled-but-configured provider's credentials.
    pub fn from_config(cfg: &Config, redis: ConnectionManager) -> Option<Self> {
        let auth = MetronAuth::from_config(cfg)?;
        // `metron_base_url` is the test/staging hook added by WP-2.8
        // (`COMIC_METRON_BASE_URL`); production leaves it unset.
        let base_url = cfg
            .metron_base_url
            .clone()
            .unwrap_or_else(|| DEFAULT_BASE_URL.to_owned());
        Some(Self::with_auth(auth, base_url, redis))
    }

    pub fn with_auth(auth: MetronAuth, base_url: String, redis: ConnectionManager) -> Self {
        let auth_header = auth.header_value();
        let http = http::build_client(USER_AGENT, DEFAULT_TIMEOUT);
        Self {
            inner: Arc::new(Inner {
                auth_header,
                base_url,
                http,
                redis,
                min_bucket: rate_limit::METRON_MIN,
                day_bucket: rate_limit::METRON_DAY,
            }),
        }
    }

    pub async fn fetch_series_cached(
        &self,
        db: &DatabaseConnection,
        external_id: &str,
    ) -> ProviderResult<GenericMetadata> {
        let ttl =
            chrono::Duration::from_std(cache::CacheEntity::Series.default_ttl().to_std().unwrap())
                .unwrap_or(chrono::Duration::hours(168));
        cache::get_or_revalidate(
            db,
            Source::Metron,
            cache::CacheEntity::Series,
            external_id,
            ttl,
            |validators| self.fetch_series_conditional_owned(external_id, validators),
        )
        .await
    }

    pub async fn fetch_issue_cached(
        &self,
        db: &DatabaseConnection,
        external_id: &str,
    ) -> ProviderResult<GenericMetadata> {
        let ttl =
            chrono::Duration::from_std(cache::CacheEntity::Issue.default_ttl().to_std().unwrap())
                .unwrap_or(chrono::Duration::hours(24));
        cache::get_or_revalidate(
            db,
            Source::Metron,
            cache::CacheEntity::Issue,
            external_id,
            ttl,
            |validators| self.fetch_issue_conditional_owned(external_id, validators),
        )
        .await
    }

    /// One page of `/api/issue/` filtered to a store-date window: what
    /// Metron lists as going on sale between `after` and `before`. This
    /// is the release calendar's only listing call
    /// ([`crate::jobs::release_calendar`]); a week of releases normally
    /// fits one page.
    ///
    /// Rows without an issue id, a series id, a number or a store date
    /// are dropped: the calendar cannot place them. The caller pages
    /// while [`CalendarIssuePage::has_next`] is set, checking its own
    /// request budget between pages.
    pub async fn list_issues_by_store_date(
        &self,
        after: NaiveDate,
        before: NaiveDate,
        page: u32,
    ) -> ProviderResult<CalendarIssuePage> {
        let params = vec![
            (
                "store_date_range_after",
                after.format("%Y-%m-%d").to_string(),
            ),
            (
                "store_date_range_before",
                before.format("%Y-%m-%d").to_string(),
            ),
            ("page_size", "100".to_owned()),
            ("page", page.max(1).to_string()),
        ];
        let envelope: Paged<MCalendarIssueItem> = self.request("/api/issue/", &params).await?;
        let issues = envelope
            .results
            .into_iter()
            .filter_map(calendar_issue_from_row)
            .collect();
        Ok(CalendarIssuePage {
            issues,
            has_next: envelope.next.is_some_and(|n| !n.trim().is_empty()),
        })
    }

    // Owned-argument shims so the `get_or_revalidate` closure can be
    // `Fn` without borrowing a `Validators` that outlives the call.
    async fn fetch_series_conditional_owned(
        &self,
        external_id: &str,
        validators: Option<Validators>,
    ) -> ProviderResult<ConditionalFetch> {
        self.fetch_series_conditional(external_id, validators.as_ref())
            .await
    }

    async fn fetch_issue_conditional_owned(
        &self,
        external_id: &str,
        validators: Option<Validators>,
    ) -> ProviderResult<ConditionalFetch> {
        self.fetch_issue_conditional(external_id, validators.as_ref())
            .await
    }

    /// Reserve both rate-limit buckets atomically. Either denial floors
    /// the caller's retry-after to the longest applicable wait so an
    /// exhausted daily budget doesn't suggest a 60s retry.
    async fn reserve_slot(&self) -> ProviderResult<()> {
        let mut redis = self.inner.redis.clone();
        let min = rate_limit::reserve(&mut redis, &self.inner.min_bucket)
            .await
            .map_err(|e| ProviderError::Transport(format!("redis: {e}")))?;
        if let Reservation::Denied { retry_after_secs } = min {
            return Err(ProviderError::QuotaExceeded { retry_after_secs });
        }
        let day = rate_limit::reserve(&mut redis, &self.inner.day_bucket)
            .await
            .map_err(|e| ProviderError::Transport(format!("redis: {e}")))?;
        if let Reservation::Denied { retry_after_secs } = day {
            return Err(ProviderError::QuotaExceeded { retry_after_secs });
        }
        Ok(())
    }

    /// One authenticated GET: bucket reservation → retrying send →
    /// budget-header capture → status classification. Returns the raw
    /// response for `2xx`, and for `304` when `validators` were sent
    /// (the caller maps that to a cache hit); every other status is an
    /// error. The last error / clear is recorded in Redis for the admin
    /// card as a side effect.
    async fn send(
        &self,
        path: &str,
        extra_query: &[(&str, String)],
        validators: Option<&Validators>,
    ) -> ProviderResult<http::Response> {
        self.reserve_slot().await?;
        let url = format!("{}{}", self.inner.base_url, path);
        let opts = http::RequestOpts {
            deadline: Some(Instant::now() + REQUEST_DEADLINE),
            ..Default::default()
        };
        let build = || {
            let mut req = self
                .inner
                .http
                .get(&url)
                .header(AUTHORIZATION, &self.inner.auth_header)
                .header(ACCEPT, "application/json");
            if !extra_query.is_empty() {
                req = req.query(extra_query);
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
        let resp =
            match http::send_with_retry(build, &opts, &|s| s.to_owned(), || self.reserve_slot())
                .await
            {
                Ok(resp) => resp,
                Err(e) => {
                    budget::record_error(&self.inner.redis, Source::Metron, &e.to_string()).await;
                    return Err(e);
                }
            };
        let windows = budget::parse_metron_headers(&resp.headers);
        self.sync_buckets(&windows).await;
        budget::store(&self.inner.redis, Source::Metron, windows.clone()).await;
        let status = resp.status;
        let not_modified = status == reqwest::StatusCode::NOT_MODIFIED && validators.is_some();
        if status.is_success() || not_modified {
            budget::clear_error(&self.inner.redis, Source::Metron).await;
            return Ok(resp);
        }
        let err = match status.as_u16() {
            401 | 403 => ProviderError::Unauthorized(resp.snippet(256)),
            404 => ProviderError::NotFound(resp.snippet(256)),
            429 => ProviderError::QuotaExceeded {
                retry_after_secs: self.drain_after_429(&resp.headers, &windows).await,
            },
            _ => ProviderError::Upstream(format!("HTTP {status}: {}", resp.snippet(256))),
        };
        budget::record_error(&self.inner.redis, Source::Metron, &err.to_string()).await;
        Err(err)
    }

    /// Metron reports its own counters on every response; make the local
    /// buckets agree, so a window that resets later than ours, or an
    /// account another client also uses, cannot lead to a request Metron
    /// will refuse.
    async fn sync_buckets(&self, windows: &[budget::RequestBudget]) {
        let now = chrono::Utc::now();
        let mut redis = self.inner.redis.clone();
        for w in windows {
            let bucket = match w.window {
                budget::BudgetWindow::Minute => &self.inner.min_bucket,
                budget::BudgetWindow::Day => &self.inner.day_bucket,
                _ => continue,
            };
            let reset_in = (w.reset_at - now).num_seconds().max(0) as u64;
            rate_limit::sync(&mut redis, bucket, w.remaining, reset_in).await;
        }
    }

    /// Metron answered 429. Close the bucket it exhausted until the later
    /// of its `Retry-After` and that window's reported reset, and return
    /// that wait: nothing is sent to Metron again before then. With no
    /// usable headers the wait is the default and the window is guessed
    /// from its length (a minute-scale wait is the burst throttle).
    async fn drain_after_429(
        &self,
        headers: &reqwest::header::HeaderMap,
        windows: &[budget::RequestBudget],
    ) -> u64 {
        let retry_after = http::retry_after_secs(headers, http::DEFAULT_RETRY_AFTER_SECS);
        let now = chrono::Utc::now();
        let mut redis = self.inner.redis.clone();
        let mut wait = retry_after;
        let mut drained = false;
        for w in windows.iter().filter(|w| w.remaining == 0) {
            let bucket = match w.window {
                budget::BudgetWindow::Minute => &self.inner.min_bucket,
                budget::BudgetWindow::Day => &self.inner.day_bucket,
                _ => continue,
            };
            let reset_in = (w.reset_at - now).num_seconds().max(0) as u64;
            let secs = retry_after.max(reset_in) + rate_limit::RESET_PAD_SECS;
            rate_limit::exhaust(&mut redis, bucket, secs).await;
            wait = wait.max(secs);
            drained = true;
        }
        if !drained {
            let bucket = if retry_after <= self.inner.min_bucket.window.as_secs() {
                &self.inner.min_bucket
            } else {
                &self.inner.day_bucket
            };
            wait = retry_after + rate_limit::RESET_PAD_SECS;
            rate_limit::exhaust(&mut redis, bucket, wait).await;
        }
        wait
    }

    async fn request<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        extra_query: &[(&str, String)],
    ) -> ProviderResult<T> {
        let resp = self.send(path, extra_query, None).await?;
        parse_body(&resp)
    }

    /// Conditional detail GET: sends the cached validators and maps a
    /// `304` to [`ConditionalFetch::NotModified`]. A fresh body comes
    /// back with the validators the upstream attached so the cache can
    /// store them for next time.
    async fn request_conditional<T: serde::de::DeserializeOwned>(
        &self,
        path: &str,
        validators: Option<&Validators>,
    ) -> ProviderResult<Option<(T, Validators)>> {
        let resp = self.send(path, &[], validators).await?;
        if resp.status == reqwest::StatusCode::NOT_MODIFIED {
            return Ok(None);
        }
        let parsed = parse_body(&resp)?;
        Ok(Some((parsed, Validators::from_headers(&resp.headers))))
    }
}

fn parse_body<T: serde::de::DeserializeOwned>(resp: &http::Response) -> ProviderResult<T> {
    serde_json::from_slice::<T>(&resp.body)
        .map_err(|e| ProviderError::InvalidResponse(format!("typed parse: {e}")))
}

// ───────── Release calendar listing ─────────

/// One issue Metron lists with a store date, as the release calendar
/// stores it. The list endpoint carries no publisher and no ComicVine
/// id; those come from the series detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CalendarIssue {
    pub issue_id: i64,
    pub series_id: i64,
    pub series_name: String,
    pub volume: Option<i32>,
    pub year_began: Option<i32>,
    pub number: String,
    pub store_date: NaiveDate,
    pub cover_date: Option<NaiveDate>,
    pub image_url: Option<String>,
    pub cover_hash: Option<String>,
    pub modified: Option<DateTime<Utc>>,
}

/// One page of [`MetronClient::list_issues_by_store_date`].
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CalendarIssuePage {
    pub issues: Vec<CalendarIssue>,
    /// Metron reported a further page.
    pub has_next: bool,
}

#[derive(Debug, Deserialize)]
struct MCalendarIssueItem {
    id: Option<i64>,
    series: Option<MCalendarSeriesRef>,
    number: Option<String>,
    store_date: Option<String>,
    cover_date: Option<String>,
    image: Option<String>,
    cover_hash: Option<String>,
    modified: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MCalendarSeriesRef {
    id: Option<i64>,
    name: Option<String>,
    volume: Option<i32>,
    year_began: Option<i32>,
}

fn calendar_issue_from_row(row: MCalendarIssueItem) -> Option<CalendarIssue> {
    let series = row.series?;
    let number = row.number.filter(|n| !n.trim().is_empty())?;
    let non_empty = |s: Option<String>| s.filter(|v| !v.trim().is_empty());
    Some(CalendarIssue {
        issue_id: row.id?,
        series_id: series.id?,
        series_name: non_empty(series.name)?.trim().to_owned(),
        volume: series.volume,
        year_began: series.year_began,
        number: number.trim().to_owned(),
        store_date: parse_date(&row.store_date)?,
        cover_date: parse_date(&row.cover_date),
        image_url: non_empty(row.image),
        cover_hash: non_empty(row.cover_hash),
        modified: parse_metron_timestamp(&row.modified),
    })
}

// ───────── Metron envelope shapes ─────────

#[derive(Debug, Deserialize)]
struct Paged<T> {
    #[allow(dead_code)]
    count: Option<u64>,
    next: Option<String>,
    #[allow(dead_code)]
    previous: Option<String>,
    results: Vec<T>,
}

#[derive(Debug, Deserialize)]
struct MNamedRef {
    id: Option<i64>,
    name: Option<String>,
}

/// One entry of a series' `associated` list.
#[derive(Debug, Deserialize)]
struct MAssociated {
    id: Option<i64>,
    /// Display label: name plus the start year, "Saga (2012)".
    series: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MSeriesType {
    #[allow(dead_code)]
    id: Option<i64>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MGenre {
    #[allow(dead_code)]
    id: Option<i64>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // fields preserved for future ranking / sort signals
struct MSeriesList {
    id: Option<i64>,
    series: Option<String>,
    year_began: Option<i32>,
    issue_count: Option<i32>,
    modified: Option<String>,
    /// Curated cross-references — the list serializer carries them, so a
    /// `?cv_id=` lookup yields the GCD id in the same request.
    #[serde(default)]
    cv_id: Option<i64>,
    #[serde(default)]
    gcd_id: Option<i64>,
}

#[derive(Debug, Deserialize)]
#[allow(dead_code)] // issue_count not yet propagated to GenericMetadata; future use
struct MSeriesDetail {
    id: Option<i64>,
    name: Option<String>,
    sort_name: Option<String>,
    volume: Option<i32>,
    series_type: Option<MSeriesType>,
    publisher: Option<MNamedRef>,
    imprint: Option<MNamedRef>,
    year_began: Option<i32>,
    year_end: Option<i32>,
    desc: Option<String>,
    issue_count: Option<i32>,
    #[serde(default)]
    genres: Vec<MGenre>,
    /// WP-7.8: Metron's linked series — `[{id, series: "Saga (2012)"}]`,
    /// untyped and symmetric (a Django self-M2M). Pre-WP-7.8 this was read
    /// as `{id, name}`, so it always came back empty.
    #[serde(default)]
    associated: Vec<MAssociated>,
    /// The series' alternative names (Metron's alias field).
    #[serde(default)]
    alt_names: Vec<String>,
    cv_id: Option<i64>,
    gcd_id: Option<i64>,
    #[serde(default)]
    resource_url: Option<String>,
    modified: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MIssueListItem {
    id: Option<i64>,
    series: Option<MIssueSeriesRef>,
    number: Option<String>,
    issue: Option<String>, // sometimes used by Metron list endpoints
    name: Option<Vec<String>>,
    cover_date: Option<String>,
    image: Option<String>,
    #[allow(dead_code)]
    modified: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MIssueSeriesRef {
    id: Option<i64>,
    name: Option<String>,
    sort_name: Option<String>,
    volume: Option<i32>,
    year_began: Option<i32>,
    series_type: Option<MSeriesType>,
    #[serde(default)]
    #[allow(dead_code)]
    genres: Vec<MGenre>,
}

#[derive(Debug, Deserialize)]
struct MCredit {
    #[allow(dead_code)]
    id: Option<i64>,
    creator: Option<String>,
    creator_id: Option<i64>,
    #[serde(default)]
    role: Vec<MNamedRef>,
}

#[derive(Debug, Deserialize)]
struct MVariant {
    name: Option<String>,
    sku: Option<String>,
    upc: Option<String>,
    image: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MReprint {
    id: Option<i64>,
    issue: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MIssueDetail {
    id: Option<i64>,
    publisher: Option<MNamedRef>,
    imprint: Option<MNamedRef>,
    series: Option<MIssueSeriesRef>,
    number: Option<String>,
    title: Option<String>,
    #[serde(default)]
    name: Vec<String>,
    cover_date: Option<String>,
    store_date: Option<String>,
    foc_date: Option<String>,
    price: Option<String>,
    rating: Option<MNamedRef>,
    sku: Option<String>,
    isbn: Option<String>,
    upc: Option<String>,
    page: Option<i32>,
    desc: Option<String>,
    image: Option<String>,
    #[allow(dead_code)]
    cover_hash: Option<String>,
    #[serde(default)]
    arcs: Vec<MNamedRef>,
    #[serde(default)]
    credits: Vec<MCredit>,
    #[serde(default)]
    characters: Vec<MNamedRef>,
    #[serde(default)]
    teams: Vec<MNamedRef>,
    #[serde(default)]
    universes: Vec<MNamedRef>,
    #[serde(default)]
    reprints: Vec<MReprint>,
    #[serde(default)]
    variants: Vec<MVariant>,
    cv_id: Option<i64>,
    gcd_id: Option<i64>,
    resource_url: Option<String>,
    modified: Option<String>,
}

// ───────── mapping helpers ─────────

/// `?cv_id=` / `?gcd_id=` for a numeric ComicVine / GCD id; `None` for
/// any other source or a non-numeric id.
fn cross_ref_params(source: Source, external_id: &str) -> Option<Vec<(&'static str, String)>> {
    let param = match source {
        Source::ComicVine => "cv_id",
        Source::Gcd => "gcd_id",
        _ => return None,
    };
    let id = external_id.trim();
    if id.is_empty() || !id.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    Some(vec![(param, id.to_owned())])
}

/// The distinct series of `?cv_id=` / `?gcd_id=` issue rows.
fn issue_rows_to_series(rows: &[MIssueListItem]) -> Vec<CrossRefSeries> {
    let mut out: Vec<CrossRefSeries> = Vec::new();
    for sr in rows.iter().filter_map(|r| r.series.as_ref()) {
        let Some(id) = sr.id.map(|i| i.to_string()) else {
            continue;
        };
        if out.iter().any(|c| c.external_id == id) {
            continue;
        }
        out.push(CrossRefSeries {
            external_id: id,
            name: sr.name.clone().filter(|n| !n.trim().is_empty()),
            year_began: sr.year_began,
            identifiers: Vec::new(),
        });
    }
    out
}

fn parse_date(raw: &Option<String>) -> Option<NaiveDate> {
    let s = raw.as_deref()?.trim();
    if s.is_empty() {
        return None;
    }
    NaiveDate::parse_from_str(s, "%Y-%m-%d").ok()
}

fn parse_metron_timestamp(raw: &Option<String>) -> Option<DateTime<Utc>> {
    let s = raw.as_deref()?.trim();
    if s.is_empty() {
        return None;
    }
    // Metron timestamps are ISO-8601 / RFC-3339 UTC.
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Utc))
}

fn parse_price(raw: &Option<String>) -> Option<f64> {
    raw.as_deref()?.trim().parse::<f64>().ok()
}

fn named_to_entity(r: &MNamedRef, entity_type: &str) -> Option<EntityCandidate> {
    let name = r.name.clone().filter(|s| !s.trim().is_empty())?;
    let identifiers = match r.id {
        Some(id) => vec![Identifier::with_canonical_url(
            Source::Metron,
            id.to_string(),
            entity_type,
        )],
        None => Vec::new(),
    };
    Some(EntityCandidate {
        name,
        identifiers,
        is_first_appearance: false,
        died_in_issue: None,
        disbanded_in_issue: None,
        position_in_arc: None,
    })
}

fn credit_to_credit(c: &MCredit) -> Vec<CreditCandidate> {
    let Some(name) = c.creator.clone().filter(|s| !s.trim().is_empty()) else {
        return Vec::new();
    };
    let identifiers = match c.creator_id {
        Some(id) => vec![Identifier::with_canonical_url(
            Source::Metron,
            id.to_string(),
            "person",
        )],
        None => Vec::new(),
    };
    if c.role.is_empty() {
        return vec![CreditCandidate {
            name,
            role: "unknown".into(),
            ordinal: None,
            identifiers,
        }];
    }
    c.role
        .iter()
        .filter_map(|r| {
            let raw = r.name.as_deref()?.trim();
            if raw.is_empty() {
                return None;
            }
            // Canonicalize Metron's role tags (`"Artist"`, `"Cover"`,
            // …) onto the ComicInfo standard names so the composer's
            // per-role filter fires. See
            // [`crate::metadata::provider::canonicalize_role`] for the
            // full mapping rationale.
            let role = crate::metadata::provider::canonicalize_role(raw)
                .map(str::to_owned)
                .unwrap_or_else(|| raw.to_lowercase());
            Some(CreditCandidate {
                name: name.clone(),
                role,
                ordinal: None,
                identifiers: identifiers.clone(),
            })
        })
        .collect()
}

/// Metron's `/api/series/` list endpoint returns its `series` field as
/// a *display* string `"Name (YYYY)"` — the volume year is appended in
/// parens and is also carried separately as `year_began`. ComicVine and
/// our local series rows use the bare title, so the embedded year would
/// (a) drag down title similarity in the matcher and (b) write
/// `"Name (YYYY)"` as the title if applied. Strip a trailing
/// parenthesized 4-digit year so the candidate name is the bare title;
/// leave names like `"2000 AD"` (no parens) untouched.
fn strip_display_year(name: &str) -> String {
    let trimmed = name.trim_end();
    if let Some(inner) = trimmed.strip_suffix(')')
        && let Some(open) = inner.rfind('(')
    {
        let year = &inner[open + 1..];
        if year.len() == 4 && year.bytes().all(|b| b.is_ascii_digit()) {
            return inner[..open].trim_end().to_owned();
        }
    }
    trimmed.to_owned()
}

/// A Metron `associated` entry as a [`ProviderSeriesRef`]: the label's
/// trailing "(YYYY)" becomes `year`. Entries without an id or label are
/// dropped.
fn associated_to_ref(a: &MAssociated) -> Option<ProviderSeriesRef> {
    let id = a.id?.to_string();
    let label = a.series.as_deref()?.trim();
    if label.is_empty() {
        return None;
    }
    let name = strip_display_year(label);
    let year = if name.len() < label.len() {
        label
            .trim_end_matches(')')
            .rsplit('(')
            .next()
            .and_then(|y| y.trim().parse::<i32>().ok())
    } else {
        None
    };
    Some(ProviderSeriesRef {
        source: Source::Metron,
        url: crate::metadata::identifier::canonical_url(Source::Metron, "series", &id),
        id,
        label: label.to_owned(),
        name,
        year,
    })
}

/// A `?cv_id=` / `?gcd_id=` list row → [`CrossRefSeries`], carrying the
/// row's own cross-references as identifiers.
fn series_list_to_cross_ref(s: &MSeriesList) -> Option<CrossRefSeries> {
    let external_id = s.id?.to_string();
    let mut identifiers = Vec::new();
    if let Some(cv) = s.cv_id {
        identifiers.push(Identifier::with_canonical_url(
            Source::ComicVine,
            cv.to_string(),
            "series",
        ));
    }
    if let Some(gcd) = s.gcd_id {
        identifiers.push(Identifier::with_canonical_url(
            Source::Gcd,
            gcd.to_string(),
            "series",
        ));
    }
    Some(CrossRefSeries {
        external_id,
        name: s.series.as_deref().map(strip_display_year),
        year_began: s.year_began,
        identifiers,
    })
}

fn series_list_to_candidate(s: &MSeriesList) -> Option<SeriesCandidate> {
    let id = s.id?;
    let external_id = id.to_string();
    Some(SeriesCandidate {
        source: Source::Metron,
        external_id: external_id.clone(),
        external_url: crate::metadata::identifier::canonical_url(
            Source::Metron,
            "series",
            &external_id,
        ),
        name: s
            .series
            .as_deref()
            .map(strip_display_year)
            .unwrap_or_default(),
        year: s.year_began,
        publisher: None,
        issue_count: s.issue_count,
        cover_image_url: None,
        deck: None,
        // Metron /api/series list response doesn't carry covers;
        // primary + variants live on the issue-detail endpoint via
        // `images[]` / `variants[]`. Populated by M5.x follow-up
        // when the orchestrator pre-fetches top-K candidate details.
        alternate_cover_urls: Vec::new(),
        // WP-5.6: the list response has no `series_type`; infer from
        // the (display-year-stripped) name.
        format: s
            .series
            .as_deref()
            .map(strip_display_year)
            .and_then(|n| crate::metadata::title_norm::infer_format_from_title(&n, None))
            .map(str::to_owned),
    })
}

fn issue_list_to_candidate(i: &MIssueListItem) -> Option<IssueCandidate> {
    let id = i.id?;
    let external_id = id.to_string();
    let series_ref = i.series.as_ref();
    Some(IssueCandidate {
        source: Source::Metron,
        external_id: external_id.clone(),
        external_url: crate::metadata::identifier::canonical_url(
            Source::Metron,
            "issue",
            &external_id,
        ),
        issue_number: i.number.clone().or_else(|| i.issue.clone()),
        name: i.name.as_ref().and_then(|v| v.first().cloned()),
        cover_date: parse_date(&i.cover_date),
        series_name: series_ref.and_then(|s| s.name.clone()),
        series_year: series_ref.and_then(|s| s.year_began),
        series_external_id: series_ref.and_then(|s| s.id.map(|n| n.to_string())),
        cover_image_url: i.image.clone(),
        // Same as series search above — variants come from the
        // issue-detail `variants[]` payload, not list responses.
        alternate_cover_urls: Vec::new(),
        // WP-5.6: the series ref's `series_type` when Metron includes
        // it, else inferred from the series name.
        format: series_ref
            .and_then(|s| s.series_type.as_ref())
            .and_then(|t| t.name.clone())
            .or_else(|| {
                series_ref
                    .and_then(|s| s.name.as_deref())
                    .and_then(|n| crate::metadata::title_norm::infer_format_from_title(n, None))
                    .map(str::to_owned)
            }),
    })
}

fn series_detail_to_metadata(s: MSeriesDetail) -> GenericMetadata {
    let external_id = s.id.map(|n| n.to_string()).unwrap_or_default();
    let mut identifiers = if external_id.is_empty() {
        Vec::new()
    } else {
        vec![Identifier::with_canonical_url(
            Source::Metron,
            external_id.clone(),
            "series",
        )]
    };
    if let Some(cv) = s.cv_id {
        identifiers.push(Identifier::with_canonical_url(
            Source::ComicVine,
            cv.to_string(),
            "series",
        ));
    }
    if let Some(gcd) = s.gcd_id {
        identifiers.push(Identifier::with_canonical_url(
            Source::Gcd,
            gcd.to_string(),
            "series",
        ));
    }
    let series_type = s.series_type.and_then(|t| t.name);
    GenericMetadata {
        series_name: s.name,
        series_sort_name: s.sort_name,
        // WP-5.6: ComicInfo-vocabulary format from the series type
        // (ongoing → None; see `metron_series_type_format`).
        format: series_type
            .as_deref()
            .and_then(crate::metadata::title_norm::metron_series_type_format)
            .map(str::to_owned),
        series_type,
        volume: s.volume,
        year_began: s.year_began,
        year_end: s.year_end,
        description: s.desc,
        publisher: s.publisher.as_ref().and_then(|p| p.name.clone()),
        imprint: s.imprint.as_ref().and_then(|p| p.name.clone()),
        // WP-7.8: aliases come from `alt_names`; `associated` lists *other*
        // series (collected editions, annuals, relaunches) and travels as
        // `related_series`.
        aliases: s
            .alt_names
            .iter()
            .map(|n| n.trim())
            .filter(|n| !n.is_empty())
            .map(str::to_owned)
            .collect(),
        related_series: s.associated.iter().filter_map(associated_to_ref).collect(),
        genres: s.genres.into_iter().filter_map(|g| g.name).collect(),
        identifiers,
        source_provider: Some(Source::Metron),
        source_external_id: if external_id.is_empty() {
            None
        } else {
            Some(external_id)
        },
        source_url: s.resource_url,
        fetched_at: Some(Utc::now()),
        upstream_modified_at: parse_metron_timestamp(&s.modified),
        ..Default::default()
    }
}

fn issue_detail_to_metadata(i: MIssueDetail) -> GenericMetadata {
    let external_id = i.id.map(|n| n.to_string()).unwrap_or_default();
    let mut identifiers = if external_id.is_empty() {
        Vec::new()
    } else {
        vec![Identifier::with_canonical_url(
            Source::Metron,
            external_id.clone(),
            "issue",
        )]
    };
    if let Some(cv) = i.cv_id {
        identifiers.push(Identifier::with_canonical_url(
            Source::ComicVine,
            cv.to_string(),
            "issue",
        ));
    }
    if let Some(gcd) = i.gcd_id {
        identifiers.push(Identifier::with_canonical_url(
            Source::Gcd,
            gcd.to_string(),
            "issue",
        ));
    }
    if let Some(isbn) = i.isbn.as_deref().filter(|s| !s.trim().is_empty()) {
        identifiers.push(Identifier::new(Source::Isbn, isbn.trim().to_owned()));
    }
    if let Some(upc) = i.upc.as_deref().filter(|s| !s.trim().is_empty()) {
        identifiers.push(Identifier::new(Source::Upc, upc.trim().to_owned()));
    }

    let series_ref = i.series.as_ref();
    let credits = i.credits.iter().flat_map(credit_to_credit).collect();
    let characters = i
        .characters
        .iter()
        .filter_map(|n| named_to_entity(n, "character"))
        .collect();
    let teams = i
        .teams
        .iter()
        .filter_map(|n| named_to_entity(n, "team"))
        .collect();
    let universes = i
        .universes
        .iter()
        .filter_map(|n| named_to_entity(n, "universe"))
        .collect();
    let story_arcs = i
        .arcs
        .iter()
        .filter_map(|n| named_to_entity(n, "story_arc"))
        .collect();
    let reprints = i
        .reprints
        .iter()
        .filter_map(|r| {
            let label = r.issue.clone()?;
            let identifiers =
                r.id.map(|id| {
                    vec![Identifier::with_canonical_url(
                        Source::Metron,
                        id.to_string(),
                        "issue",
                    )]
                })
                .unwrap_or_default();
            Some(ReprintCandidate { label, identifiers })
        })
        .collect();
    let variants = i
        .variants
        .iter()
        .map(|v| VariantCoverCandidate {
            label: v.name.clone(),
            artist_name: None,
            identifiers: {
                let mut ids = Vec::new();
                if let Some(sku) = v.sku.as_deref().filter(|s| !s.trim().is_empty()) {
                    // Metron's `sku` is a publisher catalog number, not
                    // an Identifier source we model — skip for now and
                    // surface in the variant_label via the UI.
                    let _ = sku;
                }
                if let Some(upc) = v.upc.as_deref().filter(|s| !s.trim().is_empty()) {
                    ids.push(Identifier::new(Source::Upc, upc.trim().to_owned()));
                }
                ids
            },
            image_url: v.image.clone(),
        })
        .collect();

    GenericMetadata {
        title: i.title.or_else(|| i.name.first().cloned()),
        issue_number: i.number,
        cover_date: parse_date(&i.cover_date),
        store_date: parse_date(&i.store_date),
        foc_date: parse_date(&i.foc_date),
        description: i.desc,
        cover_image_url: i.image,
        page_count: i.page,
        age_rating: i.rating.and_then(|r| r.name),
        price: parse_price(&i.price),
        sku: i.sku,
        publisher: i.publisher.as_ref().and_then(|p| p.name.clone()),
        imprint: i.imprint.as_ref().and_then(|p| p.name.clone()),
        series_name: series_ref.and_then(|s| s.name.clone()),
        series_sort_name: series_ref.and_then(|s| s.sort_name.clone()),
        series_external_id: series_ref.and_then(|s| s.id.map(|n| n.to_string())),
        volume: series_ref.and_then(|s| s.volume),
        year_began: series_ref.and_then(|s| s.year_began),
        series_type: series_ref
            .and_then(|s| s.series_type.as_ref())
            .and_then(|t| t.name.clone()),
        format: series_ref
            .and_then(|s| s.series_type.as_ref())
            .and_then(|t| t.name.as_deref())
            .and_then(crate::metadata::title_norm::metron_series_type_format)
            .map(str::to_owned),
        credits,
        characters,
        teams,
        universes,
        story_arcs,
        reprints,
        variants,
        identifiers,
        source_provider: Some(Source::Metron),
        source_external_id: if external_id.is_empty() {
            None
        } else {
            Some(external_id)
        },
        source_url: i.resource_url,
        fetched_at: Some(Utc::now()),
        upstream_modified_at: parse_metron_timestamp(&i.modified),
        ..Default::default()
    }
}

// ───────── Trait impl ─────────

#[async_trait]
impl MetadataProvider for MetronClient {
    fn id(&self) -> Source {
        Source::Metron
    }

    async fn health_check(&self) -> ProviderResult<QuotaSnapshot> {
        // Metron's lightest authenticated endpoint is a 1-result series
        // list with a no-match name. Exercises auth + parsing without
        // pulling much over the wire.
        let _: Paged<MSeriesList> = self
            .request(
                "/api/series/",
                &[
                    ("name", "__folio_health_check__".to_owned()),
                    ("page_size", "1".to_owned()),
                ],
            )
            .await?;
        self.quota().await
    }

    async fn quota(&self) -> ProviderResult<QuotaSnapshot> {
        let mut redis = self.inner.redis.clone();
        let (min_remaining, min_ttl) = rate_limit::snapshot(&mut redis, &self.inner.min_bucket)
            .await
            .map_err(|e| ProviderError::Transport(format!("redis: {e}")))?;
        let (day_remaining, day_ttl) = rate_limit::snapshot(&mut redis, &self.inner.day_bucket)
            .await
            .map_err(|e| ProviderError::Transport(format!("redis: {e}")))?;
        // Report whichever budget is the tighter constraint as the
        // headline "seconds until reset".
        let seconds_until_reset = if min_ttl == 0 && day_ttl == 0 {
            Some(0)
        } else if min_ttl == 0 {
            Some(day_ttl)
        } else if day_ttl == 0 {
            Some(min_ttl)
        } else {
            Some(min_ttl.min(day_ttl))
        };
        Ok(QuotaSnapshot {
            provider: Source::Metron,
            remaining_hour: Some(min_remaining),
            remaining_day: Some(day_remaining),
            seconds_until_reset,
        })
    }

    async fn search_series(&self, query: &SeriesQuery) -> ProviderResult<Vec<SeriesCandidate>> {
        // Search by name only — `query.year` is NOT a hard `year_began:` filter.
        // The local series year is often wrong/off-by-one, and an exact filter
        // would exclude the correct series; the tolerant
        // `orchestrator::pre_filter_series` gate (±1) handles year on the
        // returned candidates instead.
        let mut params = vec![("name", query.name.clone())];
        params.push(("page_size", query.limit.clamp(1, 100).to_string()));
        let envelope: Paged<MSeriesList> = self.request("/api/series/", &params).await?;
        Ok(envelope
            .results
            .iter()
            .filter_map(series_list_to_candidate)
            .collect())
    }

    async fn search_issue(&self, query: &IssueQuery) -> ProviderResult<Vec<IssueCandidate>> {
        // Canonicalize so a zero-padded scan value ("014") matches Metron's
        // stored "14".
        let mut params = vec![("number", canonical_issue_number(&query.issue_number))];
        if let Some(ref vol) = query.series_external_id {
            params.push(("series_id", vol.clone()));
        } else if let Some(ref name) = query.series_name {
            params.push(("series_name", name.clone()));
        }
        if let Some(year) = query.cover_year {
            // Metron filters issues by cover_year (4-digit).
            params.push(("cover_year", year.to_string()));
        }
        params.push(("page_size", query.limit.clamp(1, 100).to_string()));
        let envelope: Paged<MIssueListItem> = self.request("/api/issue/", &params).await?;
        Ok(envelope
            .results
            .iter()
            .filter_map(issue_list_to_candidate)
            .collect())
    }

    async fn fetch_series(&self, external_id: &str) -> ProviderResult<GenericMetadata> {
        let detail: MSeriesDetail = self
            .request(&format!("/api/series/{external_id}/"), &[])
            .await?;
        Ok(series_detail_to_metadata(detail))
    }

    async fn fetch_issue(&self, external_id: &str) -> ProviderResult<GenericMetadata> {
        let detail: MIssueDetail = self
            .request(&format!("/api/issue/{external_id}/"), &[])
            .await?;
        Ok(issue_detail_to_metadata(detail))
    }

    async fn fetch_series_conditional(
        &self,
        external_id: &str,
        validators: Option<&Validators>,
    ) -> ProviderResult<ConditionalFetch> {
        let fetched: Option<(MSeriesDetail, Validators)> = self
            .request_conditional(&format!("/api/series/{external_id}/"), validators)
            .await?;
        Ok(match fetched {
            None => ConditionalFetch::NotModified,
            Some((detail, validators)) => ConditionalFetch::Fresh {
                payload: Box::new(series_detail_to_metadata(detail)),
                validators,
            },
        })
    }

    async fn fetch_issue_conditional(
        &self,
        external_id: &str,
        validators: Option<&Validators>,
    ) -> ProviderResult<ConditionalFetch> {
        let fetched: Option<(MIssueDetail, Validators)> = self
            .request_conditional(&format!("/api/issue/{external_id}/"), validators)
            .await?;
        Ok(match fetched {
            None => ConditionalFetch::NotModified,
            Some((detail, validators)) => ConditionalFetch::Fresh {
                payload: Box::new(issue_detail_to_metadata(detail)),
                validators,
            },
        })
    }

    async fn list_series_issue_numbers(
        &self,
        series_external_id: &str,
    ) -> ProviderResult<Vec<String>> {
        let mut numbers = Vec::new();
        let mut page = 1u32;
        loop {
            let params = vec![
                ("series_id", series_external_id.to_owned()),
                ("page_size", "100".to_owned()),
                ("page", page.to_string()),
            ];
            let envelope: Paged<MIssueListItem> = self.request("/api/issue/", &params).await?;
            for it in &envelope.results {
                if let Some(n) = it.number.clone().or_else(|| it.issue.clone()) {
                    numbers.push(canonical_issue_number(&n));
                }
            }
            // Stop on the last page; the 50-page cap is a runaway guard
            // (5000 issues — far beyond any real series).
            if envelope.next.is_none() || envelope.results.is_empty() {
                break;
            }
            page += 1;
            if page > 50 {
                // Don't truncate silently — a series past 5000 issues is
                // unheard of, but if it happens the un-enumerated tail
                // would be mis-read as an uncovered gap by auto-split.
                tracing::warn!(
                    series_id = series_external_id,
                    "metron: series issue enumeration hit the 50-page cap; coverage may be incomplete"
                );
                break;
            }
        }
        Ok(numbers)
    }

    fn enumerates_series_issues(&self) -> bool {
        true
    }

    /// `GET /api/issue/?series_id=<id>&page_size=100&page=N` — the same
    /// listing [`Self::list_series_issue_numbers`] walks, keeping each
    /// issue's id and cover date (the list serializer carries both).
    async fn list_series_issues(
        &self,
        series_external_id: &str,
        opts: &IssueListOpts,
    ) -> ProviderResult<ProviderSeriesIssues> {
        let max_pages = if opts.max_pages == 0 {
            50
        } else {
            opts.max_pages
        };
        let mut out = ProviderSeriesIssues {
            complete: true,
            dates_complete: true,
            ..Default::default()
        };
        let mut seen: HashSet<String> = HashSet::new();
        let mut page = 1u32;
        loop {
            if out.requests >= max_pages {
                out.complete = false;
                tracing::warn!(
                    series_id = series_external_id,
                    pages = out.requests,
                    "metron: series issue listing hit its page cap; coverage may be incomplete"
                );
                break;
            }
            let params = vec![
                ("series_id", series_external_id.to_owned()),
                ("page_size", "100".to_owned()),
                ("page", page.to_string()),
            ];
            let envelope: Paged<MIssueListItem> = self.request("/api/issue/", &params).await?;
            out.requests += 1;
            for it in &envelope.results {
                if out.series_name.is_none()
                    && let Some(sr) = it.series.as_ref()
                {
                    out.series_name = sr.name.clone().filter(|s| !s.trim().is_empty());
                    out.year_began = sr.year_began;
                }
                let Some(raw) = it.number.clone().or_else(|| it.issue.clone()) else {
                    continue;
                };
                let number = canonical_issue_number(&raw);
                if number.is_empty() || !seen.insert(number.clone()) {
                    continue;
                }
                out.issues.push(ProviderIssue {
                    external_id: it.id.map(|i| i.to_string()),
                    number,
                    cover_date: parse_date(&it.cover_date),
                    year_only: false,
                });
            }
            if envelope.next.is_none() || envelope.results.is_empty() {
                break;
            }
            page += 1;
        }
        Ok(out)
    }

    async fn find_series_by_cross_ref(
        &self,
        source: Source,
        external_id: &str,
    ) -> ProviderResult<Vec<CrossRefSeries>> {
        // Metron's series filter takes the numeric ComicVine / GCD ids
        // (`SeriesFilter.cv_id` / `.gcd_id`, exact lookups).
        let Some(params) = cross_ref_params(source, external_id) else {
            return Ok(Vec::new());
        };
        let envelope: Paged<MSeriesList> = self.request("/api/series/", &params).await?;
        Ok(envelope
            .results
            .iter()
            .filter_map(series_list_to_cross_ref)
            .collect())
    }

    async fn find_issue_series_by_cross_ref(
        &self,
        source: Source,
        external_id: &str,
    ) -> ProviderResult<Vec<CrossRefSeries>> {
        // `IssueFilter.cv_id` / `.gcd_id` (exact). A list row carries its
        // series ref, so the series comes back in the same request.
        let Some(params) = cross_ref_params(source, external_id) else {
            return Ok(Vec::new());
        };
        let envelope: Paged<MIssueListItem> = self.request("/api/issue/", &params).await?;
        Ok(issue_rows_to_series(&envelope.results))
    }

    async fn fetch_cover(&self, url: &str) -> ProviderResult<Vec<u8>> {
        // Cover URLs hit the static.metron.cloud CDN — no auth, no
        // rate-limit slot.
        // https-only + magic-sniffed (SE-6, WP-6.3).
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
    fn strip_display_year_drops_trailing_paren_year_only() {
        // Metron's list `series` display string carries the volume year.
        assert_eq!(
            strip_display_year("Absolute Carnage (2019)"),
            "Absolute Carnage"
        );
        assert_eq!(strip_display_year("Saga (2012)"), "Saga");
        // A name that legitimately contains digits but no trailing paren
        // year is left intact.
        assert_eq!(strip_display_year("2000 AD"), "2000 AD");
        assert_eq!(strip_display_year("Spider-Man 2099"), "Spider-Man 2099");
        // Parenthetical that isn't a 4-digit year stays.
        assert_eq!(
            strip_display_year("Daredevil (Vol. 2)"),
            "Daredevil (Vol. 2)"
        );
        // Bare title is a no-op.
        assert_eq!(strip_display_year("Absolute Carnage"), "Absolute Carnage");
    }

    #[test]
    fn series_list_candidate_strips_display_year() {
        let raw = json!({
            "id": 2311,
            "series": "Absolute Carnage (2019)",
            "year_began": 2019,
            "issue_count": 5,
            "modified": "2024-01-15T12:34:56Z"
        });
        let list: MSeriesList = serde_json::from_value(raw).unwrap();
        let cand = series_list_to_candidate(&list).unwrap();
        assert_eq!(cand.name, "Absolute Carnage");
        assert_eq!(cand.year, Some(2019));
    }

    #[test]
    fn series_detail_promotes_cv_and_gcd_ids() {
        let raw = json!({
            "id": 123,
            "name": "Saga",
            "sort_name": "Saga",
            "volume": 1,
            "series_type": {"id": 1, "name": "Ongoing Series"},
            "publisher": {"id": 5, "name": "Image Comics"},
            "imprint": null,
            "year_began": 2012,
            "year_end": null,
            "desc": "Sci-fi epic.",
            "issue_count": 60,
            "genres": [{"id": 1, "name": "Science-Fiction"}],
            "associated": [
                {"id": 9, "series": "Saga Compendium (2019)"},
                {"id": 10, "series": "Saga TPB"},
                {"series": "no id"}
            ],
            "alt_names": ["Saga (Image)", "  "],
            "cv_id": 12345,
            "gcd_id": 98765,
            "resource_url": "https://metron.cloud/series/saga-2012/",
            "modified": "2024-01-15T12:34:56.123456Z"
        });
        let detail: MSeriesDetail = serde_json::from_value(raw).unwrap();
        let m = series_detail_to_metadata(detail);
        assert_eq!(m.series_name.as_deref(), Some("Saga"));
        assert_eq!(m.year_began, Some(2012));
        assert_eq!(m.publisher.as_deref(), Some("Image Comics"));
        // WP-7.8: aliases come from `alt_names` only — never `associated`.
        assert_eq!(m.aliases, vec!["Saga (Image)"]);
        assert_eq!(m.related_series.len(), 2);
        let compendium = &m.related_series[0];
        assert_eq!(compendium.source, Source::Metron);
        assert_eq!(compendium.id, "9");
        assert_eq!(compendium.label, "Saga Compendium (2019)");
        assert_eq!(compendium.name, "Saga Compendium");
        assert_eq!(compendium.year, Some(2019));
        assert!(compendium.url.as_deref().is_some_and(|u| u.contains("9")));
        let tpb = &m.related_series[1];
        assert_eq!((tpb.name.as_str(), tpb.year), ("Saga TPB", None));
        // 3 identifiers: Metron self + CV + GCD.
        assert_eq!(m.identifiers.len(), 3);
        let by_source = |s: Source| m.identifiers.iter().find(|i| i.source == s);
        assert_eq!(
            by_source(Source::Metron).map(|i| i.id.as_str()),
            Some("123")
        );
        assert_eq!(
            by_source(Source::ComicVine).map(|i| i.id.as_str()),
            Some("12345")
        );
        assert_eq!(by_source(Source::Gcd).map(|i| i.id.as_str()), Some("98765"));
    }

    #[test]
    fn series_type_populates_series_type_and_format() {
        // WP-5.6: ongoing keeps series_type but writes no Format.
        let ongoing: MSeriesDetail = serde_json::from_value(json!({
            "id": 1, "name": "Saga",
            "series_type": {"id": 1, "name": "Ongoing Series"}
        }))
        .unwrap();
        let m = series_detail_to_metadata(ongoing);
        assert_eq!(m.series_type.as_deref(), Some("Ongoing Series"));
        assert_eq!(m.format, None);
        let tpb: MSeriesDetail = serde_json::from_value(json!({
            "id": 2, "name": "Saga",
            "series_type": {"id": 5, "name": "Trade Paperback"}
        }))
        .unwrap();
        let m = series_detail_to_metadata(tpb);
        assert_eq!(m.series_type.as_deref(), Some("Trade Paperback"));
        assert_eq!(m.format.as_deref(), Some("TPB"));
    }

    #[test]
    fn issue_list_candidate_carries_format_hint() {
        let typed: MIssueListItem = serde_json::from_value(json!({
            "id": 7, "number": "1",
            "series": {"id": 3, "name": "X-Men Annual", "year_began": 2020,
                       "series_type": {"id": 9, "name": "Annual Series"}}
        }))
        .unwrap();
        let c = issue_list_to_candidate(&typed).unwrap();
        assert_eq!(c.format.as_deref(), Some("Annual Series"));
        // No series_type in the list payload → inferred from the name.
        let untyped: MIssueListItem = serde_json::from_value(json!({
            "id": 8, "number": "1",
            "series": {"id": 4, "name": "Saga TPB", "year_began": 2012}
        }))
        .unwrap();
        assert_eq!(
            issue_list_to_candidate(&untyped).unwrap().format.as_deref(),
            Some("TPB")
        );
    }

    #[test]
    fn issue_detail_explodes_multi_role_credits_and_carries_barcodes() {
        let raw = json!({
            "id": 456,
            "publisher": {"id": 5, "name": "Image Comics"},
            "imprint": null,
            "series": {
                "id": 123,
                "name": "Saga",
                "sort_name": "Saga",
                "volume": 1,
                "year_began": 2012,
                "series_type": {"id": 1, "name": "Ongoing Series"},
                "genres": []
            },
            "number": "1",
            "title": "Chapter One",
            "name": ["Chapter One"],
            "cover_date": "2012-03-14",
            "store_date": "2012-03-14",
            "foc_date": null,
            "price": "2.99",
            "rating": {"id": 1, "name": "Teen Plus"},
            "sku": "JAN120494",
            "isbn": "",
            "upc": "75960608437600111",
            "page": 36,
            "desc": "Premiere issue.",
            "image": "https://static.metron.cloud/saga-1.jpg",
            "cover_hash": "abc",
            "arcs": [{"id": 10, "name": "Beginning"}],
            "credits": [
                {"id": 1, "creator": "Brian K. Vaughan", "creator_id": 7, "role": [{"id": 1, "name": "Writer"}, {"id": 9, "name": "Cover"}]},
                {"id": 2, "creator": "Fiona Staples", "creator_id": 8, "role": [{"id": 2, "name": "Artist"}]}
            ],
            "characters": [{"id": 100, "name": "Hazel"}],
            "teams": [],
            "universes": [],
            "reprints": [],
            "variants": [],
            "cv_id": 67890,
            "gcd_id": 11111,
            "resource_url": "https://metron.cloud/issue/saga-1-2012/",
            "modified": "2024-02-20T08:00:00Z"
        });
        let detail: MIssueDetail = serde_json::from_value(raw).unwrap();
        let m = issue_detail_to_metadata(detail);
        assert_eq!(m.issue_number.as_deref(), Some("1"));
        assert_eq!(m.title.as_deref(), Some("Chapter One"));
        assert_eq!(m.price, Some(2.99));
        assert_eq!(m.page_count, Some(36));
        assert_eq!(m.age_rating.as_deref(), Some("Teen Plus"));
        assert_eq!(m.series_name.as_deref(), Some("Saga"));
        assert_eq!(m.volume, Some(1));
        // 3 credits: BKV's two roles ("Writer" + "Cover") exploded
        // plus Fiona's single "Artist" role. Roles are canonicalized
        // onto the ComicInfo standard names (`Cover`/`Artist` →
        // `CoverArtist`/`Penciller`) at the provider boundary.
        assert_eq!(m.credits.len(), 3);
        assert!(m.credits.iter().any(|c| c.role == "Writer"));
        assert!(m.credits.iter().any(|c| c.role == "CoverArtist"));
        assert!(m.credits.iter().any(|c| c.role == "Penciller"));
        // Identifiers: Metron self + CV + GCD + UPC (ISBN empty → skipped).
        let ids: Vec<_> = m.identifiers.iter().map(|i| i.source).collect();
        assert!(ids.contains(&Source::Metron));
        assert!(ids.contains(&Source::ComicVine));
        assert!(ids.contains(&Source::Gcd));
        assert!(ids.contains(&Source::Upc));
        assert!(!ids.contains(&Source::Isbn));
        assert_eq!(m.characters.len(), 1);
        assert_eq!(m.story_arcs.len(), 1);
    }

    #[test]
    fn issue_reprints_carry_label_and_metron_id() {
        // WP-7.8: wire shape `[{id, issue: "<series> #N"}]`.
        let detail: MIssueDetail = serde_json::from_value(json!({
            "id": 900,
            "reprints": [
                {"id": 456, "issue": "Saga (2012) #1"},
                {"issue": "Saga (2012) #2"},
                {"id": 7}
            ]
        }))
        .unwrap();
        let m = issue_detail_to_metadata(detail);
        assert_eq!(m.reprints.len(), 2, "entries without a label are dropped");
        assert_eq!(m.reprints[0].label, "Saga (2012) #1");
        assert_eq!(m.reprints[0].identifiers[0].source, Source::Metron);
        assert_eq!(m.reprints[0].identifiers[0].id, "456");
        assert!(m.reprints[1].identifiers.is_empty());
    }

    #[test]
    fn parses_metron_rfc3339_timestamps() {
        let ts = parse_metron_timestamp(&Some("2024-01-15T12:34:56Z".into()));
        assert!(ts.is_some());
        assert!(parse_metron_timestamp(&Some("nonsense".into())).is_none());
    }

    #[test]
    fn parses_metron_price_strings() {
        assert_eq!(parse_price(&Some("2.99".into())), Some(2.99));
        assert_eq!(parse_price(&Some("4".into())), Some(4.0));
        assert!(parse_price(&Some("".into())).is_none());
        assert!(parse_price(&None).is_none());
    }
}

// ───────── entity records (character / team / story arc / creator) ─────────
//
// Metron is the identity source for the landing pages: its record names
// the ComicVine and GCD ids, so a Metron match resolves the ComicVine
// record with no search step. Metron has no location endpoint, and no
// issue list for a creator.

/// The kinds Metron serves entity records for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MetronEntityKind {
    Character,
    Team,
    StoryArc,
    /// `/api/creator/`, roadmap WP-9.9.
    Creator,
}

impl MetronEntityKind {
    fn path(self) -> &'static str {
        match self {
            Self::Character => "character",
            Self::Team => "team",
            Self::StoryArc => "arc",
            Self::Creator => "creator",
        }
    }

    /// Does `/api/<kind>/{id}/issue_list/` exist? Not for creators.
    pub fn has_issue_list(self) -> bool {
        !matches!(self, Self::Creator)
    }
}

/// One hit of an entity name search (`/api/<kind>/?name=`).
#[derive(Clone, Debug)]
pub struct MetronEntityHit {
    pub id: i64,
    pub name: String,
}

/// A Metron entity record as the landing page consumes it.
#[derive(Clone, Debug, Default)]
pub struct MetronEntityRecord {
    pub id: i64,
    pub name: String,
    pub aliases: Vec<String>,
    pub description: Option<String>,
    pub image_url: Option<String>,
    pub creators: Vec<String>,
    pub teams: Vec<String>,
    pub universes: Vec<String>,
    pub cv_id: Option<i64>,
    pub gcd_id: Option<i64>,
    pub resource_url: Option<String>,
    /// Creators only: `YYYY-MM-DD`.
    pub birth: Option<String>,
    pub death: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MEntityListRow {
    id: Option<i64>,
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct MEntityDetail {
    id: Option<i64>,
    name: Option<String>,
    #[serde(default)]
    alias: Option<Vec<String>>,
    desc: Option<String>,
    image: Option<String>,
    #[serde(default)]
    creators: Option<Vec<MNamedRef>>,
    #[serde(default)]
    teams: Option<Vec<MNamedRef>>,
    #[serde(default)]
    universes: Option<Vec<MNamedRef>>,
    cv_id: Option<i64>,
    gcd_id: Option<i64>,
    resource_url: Option<String>,
    birth: Option<String>,
    death: Option<String>,
}

fn m_names(list: &Option<Vec<MNamedRef>>) -> Vec<String> {
    list.iter()
        .flatten()
        .filter_map(|n| n.name.as_deref().map(str::trim))
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
        .collect()
}

impl MetronClient {
    /// `GET /api/<kind>/?name=<name>` — name search (one page).
    pub async fn search_entities(
        &self,
        kind: MetronEntityKind,
        name: &str,
    ) -> ProviderResult<Vec<MetronEntityHit>> {
        let envelope: Paged<MEntityListRow> = self
            .request(
                &format!("/api/{}/", kind.path()),
                &[("name", name.to_owned()), ("page_size", "50".to_owned())],
            )
            .await?;
        Ok(envelope
            .results
            .into_iter()
            .filter_map(|r| {
                Some(MetronEntityHit {
                    id: r.id?,
                    name: r.name?.trim().to_owned(),
                })
            })
            .collect())
    }

    /// `GET /api/<kind>/{id}/` — one entity record.
    pub async fn fetch_entity(
        &self,
        kind: MetronEntityKind,
        external_id: &str,
    ) -> ProviderResult<MetronEntityRecord> {
        let d: MEntityDetail = self
            .request(&format!("/api/{}/{external_id}/", kind.path()), &[])
            .await?;
        let (Some(id), Some(name)) = (d.id, d.name.as_deref().map(str::trim)) else {
            return Err(ProviderError::NotFound(format!(
                "{}/{external_id}",
                kind.path()
            )));
        };
        Ok(MetronEntityRecord {
            id,
            name: name.to_owned(),
            aliases: d
                .alias
                .unwrap_or_default()
                .into_iter()
                .map(|a| a.trim().to_owned())
                .filter(|a| !a.is_empty())
                .collect(),
            description: d.desc.filter(|s| !s.trim().is_empty()),
            image_url: d.image.filter(|s| !s.trim().is_empty()),
            creators: m_names(&d.creators),
            teams: m_names(&d.teams),
            universes: m_names(&d.universes),
            cv_id: d.cv_id,
            gcd_id: d.gcd_id,
            resource_url: d.resource_url,
            birth: d.birth.filter(|s| !s.trim().is_empty()),
            death: d.death.filter(|s| !s.trim().is_empty()),
        })
    }

    /// `GET /api/<kind>/{id}/issue_list/` — only the total is read: the
    /// number of issues Metron lists for the entity (one request).
    pub async fn count_entity_issues(
        &self,
        kind: MetronEntityKind,
        external_id: &str,
    ) -> ProviderResult<Option<u64>> {
        let envelope: Paged<serde_json::Value> = self
            .request(
                &format!("/api/{}/{external_id}/issue_list/", kind.path()),
                &[("page_size", "1".to_owned())],
            )
            .await?;
        Ok(envelope.count)
    }
}
