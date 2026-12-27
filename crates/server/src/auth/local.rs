//! Local-mode auth handlers (§17.1).
//!
//! Routes mounted under `/auth/`:
//!
//!   POST  /auth/local/register
//!   POST  /auth/local/login
//!   POST  /auth/refresh         (cross-mode; works for OIDC users too)
//!   POST  /auth/logout          (cross-mode)
//!   GET   /auth/me              (cross-mode)
//!   GET   /auth/local/confirm-email-change   (link mailed by PATCH /me/account)
//!
//! Local self-serve recovery (verify-email, request-password-reset,
//! reset-password, resend-verification) is wired and uses the SMTP
//! sender configured under /admin/email.

use axum::{
    Extension, Json,
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Redirect},
};
use axum_extra::extract::CookieJar;
use entity::user::{UserRole, UserState};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, EntityTrait, PaginatorTrait, QueryFilter, QuerySelect, Set,
    TransactionTrait,
};
use serde::{Deserialize, Serialize};
use std::time::Duration;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::api::form_or_json::{FormOrJson, ResponseFormat, redirect_with_error};
use crate::config::AuthMode;
use crate::email::templates;
use crate::middleware::RequestContext;
use crate::middleware::rate_limit;
use crate::state::AppState;

use super::CurrentUser;
use super::cookies::{
    self, REFRESH_COOKIE, csrf_cookie, new_csrf_token, new_refresh_token_raw, refresh_cookie,
    session_cookie, sha256_hex,
};
use super::email_token::{self, TokenPurpose};
use super::password;
use super::preferences::{
    AccentColor, CornerRadius, Density, EffectPrefs, EffectPrefsPatch, FitMode, Motion,
    PageAnimation, PageLine, ReadingDirection, Theme, ViewMode, opt_from_db,
};

use entity::auth_session::{self, ActiveModel as SessionAM, Entity as SessionEntity};
use entity::email_change_request::{self, Entity as EmailChangeEntity};
use entity::password_reset_use::{
    self, ActiveModel as PasswordResetUseAM, Entity as PasswordResetUseEntity,
};
use entity::user::{self, ActiveModel as UserAM, Entity as UserEntity};

// Access + refresh TTLs are operator-tunable via `COMIC_JWT_ACCESS_TTL` and
// `COMIC_JWT_REFRESH_TTL` (parsed at startup; see `Config::access_ttl` /
// `Config::refresh_ttl`). Defaults are 1h / 30d: the web client refreshes
// silently on a 401, and a session ends for good `session_max_age` (90d by
// default) after sign-in.

pub fn routes() -> OpenApiRouter<AppState> {
    // Each rate-limited route lives in its own sub-router so `route_layer`
    // applies only to that handler. The five routes without a per-route
    // bucket go through the top-level `.routes(...)` call.
    //
    // Recovery flow (M4). All four use the failed-auth Redis sentinel
    // through their per-route rate-limit bucket; bodies are intentionally
    // generic (e.g. always 204 / never confirm email-existence) so the
    // endpoints don't double as user-enumeration oracles.
    OpenApiRouter::new()
        .routes(routes!(refresh))
        .routes(routes!(logout))
        .routes(routes!(me))
        .routes(routes!(update_preferences))
        .merge(
            OpenApiRouter::new()
                .routes(routes!(register))
                .route_layer(rate_limit::REGISTER.build()),
        )
        .merge(
            OpenApiRouter::new()
                .routes(routes!(login))
                .route_layer(rate_limit::LOGIN.build()),
        )
        .merge(
            OpenApiRouter::new()
                .routes(routes!(verify_email))
                .routes(routes!(resend_verification))
                .route_layer(rate_limit::RESEND_VERIFICATION.build()),
        )
        .merge(
            OpenApiRouter::new()
                .routes(routes!(request_password_reset))
                .route_layer(rate_limit::PASSWORD_RESET_REQUEST.build()),
        )
        .merge(
            OpenApiRouter::new()
                .routes(routes!(reset_password))
                .route_layer(rate_limit::PASSWORD_RESET_REDEEM.build()),
        )
        // Redeeming an email-change link is the same kind of action as
        // redeeming a reset link; its own layer, so its own token store.
        .merge(
            OpenApiRouter::new()
                .routes(routes!(confirm_email_change))
                .route_layer(rate_limit::PASSWORD_RESET_REDEEM.build()),
        )
}

// ────────────── DTOs ──────────────

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RegisterReq {
    pub email: String,
    pub password: String,
    pub display_name: Option<String>,
    /// Progressive-enhancement redirect target for the no-JS form path.
    /// Validated through `is_safe_redirect_target` before any 303. Ignored
    /// by the JSON path (the client routes via `useRouter().push`).
    #[serde(default)]
    pub next: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct LoginReq {
    pub email: String,
    pub password: String,
    /// Progressive-enhancement redirect target for the no-JS form path.
    /// Validated through `is_safe_redirect_target` before any 303. Ignored
    /// by the JSON path.
    #[serde(default)]
    pub next: Option<String>,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MeResp {
    pub id: String,
    pub email: Option<String>,
    /// True when `/me/account` accepts email edits for this user.
    pub email_editable: bool,
    /// The address an email change is waiting to be confirmed at (the
    /// link went to it), or `null` when no change is pending. `email` keeps
    /// the current address until the link is opened.
    #[serde(default)]
    pub pending_email: Option<String>,
    /// True when `/me/account` accepts local password changes for this user.
    pub password_editable: bool,
    pub display_name: String,
    pub role: UserRole,
    pub csrf_token: String,
    /// Phase 3: per-user reader direction preference. `null` means "auto"
    /// (the reader still falls back to ComicInfo `Manga=YesAndRightToLeft`
    /// detection per series).
    #[serde(default)]
    pub default_reading_direction: Option<ReadingDirection>,
    /// M4: reader default fit mode.
    #[serde(default)]
    pub default_fit_mode: Option<FitMode>,
    /// M4: reader default view mode.
    #[serde(default)]
    pub default_view_mode: Option<ViewMode>,
    /// v0.3.44 / v0.3.45: reader page-turn animation. `null` means
    /// "use the reader's built-in default" (currently `slide`); fresh
    /// users start here. Webtoon view ignores this regardless.
    #[serde(default)]
    pub default_page_animation: Option<PageAnimation>,
    /// Default for the reader's "cover stands alone in double-page view"
    /// toggle. Per-series localStorage overrides at runtime.
    pub default_cover_solo: bool,
    /// M4: theme token.
    #[serde(default)]
    pub theme: Option<Theme>,
    /// M4: accent palette token.
    #[serde(default)]
    pub accent_color: Option<AccentColor>,
    /// M4: density token.
    #[serde(default)]
    pub density: Option<Density>,
    /// Corner radius token (shadcn plan PR 6).
    #[serde(default)]
    pub corner_radius: Option<CornerRadius>,
    /// Motion token (shadcn plan PR 6).
    #[serde(default)]
    pub motion: Option<Motion>,
    /// M4: per-action keybind overrides for the reader. Empty object means
    /// "use defaults".
    #[serde(default)]
    pub keybinds: serde_json::Value,
    /// M6a: per-user opt-out for reading-activity capture.
    pub activity_tracking_enabled: bool,
    /// M6a: IANA timezone string for daily-bucket aggregations.
    pub timezone: String,
    /// M6a: minimum accumulated active ms before a session is recorded.
    pub reading_min_active_ms: i32,
    /// M6a: minimum distinct pages before a session is recorded.
    pub reading_min_pages: i32,
    /// M6a: idle threshold (ms) after which the client ends the session.
    pub reading_idle_ms: i32,
    /// Human-URLs M3: BCP-47 language tag used for the `NEXT_LOCALE` cookie
    /// and next-intl message bundle selection.
    pub language: String,
    /// Stats v2: opt-out from server-wide aggregates. When true, admin
    /// dashboards exclude this user's sessions from totals/top-series. Does
    /// not affect personal `/me/reading-stats`.
    pub exclude_from_aggregates: bool,
    /// Markers M8: when true, /settings renders a count badge on the
    /// Bookmarks sidebar row. Default false.
    pub show_marker_count: bool,
    /// Per-user override of the home-page rail cap. Replaces the
    /// previous hard-coded `MAX_PIN_COUNT = 12` constant. Range
    /// 1..=50 enforced by DB CHECK + PATCH validation. Default 12.
    pub max_rails_per_page: i32,
    /// Cover stack style for reading-list and collection cards: one of
    /// `straight`, `hand`, `arc`, `pile`, `pickup`.
    pub cover_stack_style: String,
    /// On/off switches for decorative effects; a missing key means the
    /// web's built-in default.
    pub effects: EffectPrefs,
    /// When the first-run tour was finished or skipped; `null` means the
    /// web shows it on the next visit to Home.
    pub onboarding_completed_at: Option<chrono::DateTime<chrono::FixedOffset>>,
    /// Reader display preferences that follow the account (audit 2026-11
    /// F6/F7). Each is `null` until the account has set it; while `null`
    /// the reader keeps the browser's own stored value and adopts it on
    /// the first change. CSS `brightness()` multiplier, 0.5..=1.5.
    pub reader_brightness: Option<f64>,
    /// CSS `sepia()` amount, 0..=1.
    pub reader_sepia: Option<f64>,
    /// CSS `grayscale()` percent, 0..=100.
    pub reader_grayscale: Option<i32>,
    /// Night mode: the page surface is colour-inverted.
    pub reader_invert: Option<bool>,
    /// Colour temperature, -50 (cool) ..= 50 (warm); 0 is neutral.
    pub reader_warmth: Option<i32>,
    /// CSS `contrast()` percent, 50..=150.
    pub reader_contrast: Option<i32>,
    /// "Keep zoom between pages" in the reader.
    pub reader_zoom_persist: Option<bool>,
    /// When the reader shows its page line. `null` = never chosen (shown
    /// with the controls).
    #[serde(default)]
    pub reader_page_line: Option<PageLine>,
    /// Count annuals / one-shots / specials / TPBs toward a series'
    /// collection completeness (remediation B9). Default false: only the
    /// main run is compared with the publisher total. A per-series
    /// override (`PUT /me/series/{series_id}/completion-prefs`) wins.
    pub count_specials_in_completeness: bool,
}

/// `PATCH /me/preferences` request body. Every field is optional; when a key
/// is absent the prior value is preserved. To clear a stored value, send
/// `null` (where the type allows).
#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct PreferencesReq {
    /// `null` clears the preference.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub default_reading_direction: Option<Option<ReadingDirection>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub default_fit_mode: Option<Option<FitMode>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub default_view_mode: Option<Option<ViewMode>>,
    /// `null` clears the preference (server falls back to the reader's
    /// built-in default of `slide`).
    #[serde(default, deserialize_with = "deserialize_some")]
    pub default_page_animation: Option<Option<PageAnimation>>,
    /// Default cover-solo toggle; absent leaves the prior value untouched.
    pub default_cover_solo: Option<bool>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub theme: Option<Option<Theme>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub accent_color: Option<Option<AccentColor>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub density: Option<Option<Density>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub corner_radius: Option<Option<CornerRadius>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub motion: Option<Option<Motion>>,
    /// Replace the entire keybinds object. Send `{}` to clear all overrides.
    pub keybinds: Option<serde_json::Value>,
    /// M6a: opt-out toggle. `false` disables the client tracker hook.
    pub activity_tracking_enabled: Option<bool>,
    /// M6a: IANA timezone string. Server validates it's parseable; an unknown
    /// zone is rejected so the heatmap can't silently fall back to UTC.
    pub timezone: Option<String>,
    /// M6a: minimum active ms (1000..=600_000).
    pub reading_min_active_ms: Option<i32>,
    /// M6a: minimum distinct pages (1..=200).
    pub reading_min_pages: Option<i32>,
    /// M6a: idle threshold ms (30_000..=1_800_000).
    pub reading_idle_ms: Option<i32>,
    /// Human-URLs M3: BCP-47 language tag. Validated against the supported
    /// locale list — sending an unknown value 400s rather than silently
    /// falling back.
    pub language: Option<String>,
    /// Stats v2: privacy toggle. When true, admin server-wide aggregates
    /// exclude this user's sessions.
    pub exclude_from_aggregates: Option<bool>,
    /// Markers M8: per-user toggle for the Bookmarks sidebar count
    /// badge. Default false.
    pub show_marker_count: Option<bool>,
    /// Override the home-page rail cap. 1..=50; validated server-
    /// side and at the DB CHECK constraint. Default 12 preserves
    /// the prior behaviour for users who never touch this.
    pub max_rails_per_page: Option<i32>,
    /// One of `straight`, `hand`, `arc`, `pile`, `pickup`; anything else 422s.
    #[serde(default)]
    pub cover_stack_style: Option<String>,
    /// Effect switches, merged into the stored object: `true`/`false`
    /// overwrite, `null` resets that effect to its default, absent keys are
    /// left alone. Unknown keys or non-boolean values 400.
    #[serde(default)]
    pub effects: Option<EffectPrefsPatch>,
    /// `true` marks the first-run tour finished (or skipped); `false`
    /// clears it so the tour runs again on the next visit to Home.
    #[serde(default)]
    pub onboarding_completed: Option<bool>,
    /// Reader display preferences (audit 2026-11 F6/F7). Absent leaves the
    /// stored value; `null` clears it so the reader falls back to its
    /// browser value / built-in default. Ranges: brightness 0.5..=1.5.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_brightness: Option<Option<f64>>,
    /// 0..=1.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_sepia: Option<Option<f64>>,
    /// 0..=100.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_grayscale: Option<Option<i32>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_invert: Option<Option<bool>>,
    /// -50..=50.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_warmth: Option<Option<i32>>,
    /// 50..=150.
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_contrast: Option<Option<i32>>,
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_zoom_persist: Option<Option<bool>>,
    /// `null` clears the preference (back to `controls`).
    #[serde(default, deserialize_with = "deserialize_some")]
    pub reader_page_line: Option<Option<PageLine>>,
    /// Count annuals and specials toward series completion (B9).
    pub count_specials_in_completeness: Option<bool>,
}

/// `serde` helper: distinguish "absent" (None) from "explicit null"
/// (Some(None)) so PATCH semantics work — present-but-null clears the field,
/// absent leaves it untouched.
fn deserialize_some<'de, T, D>(deserializer: D) -> Result<Option<Option<T>>, D::Error>
where
    T: Deserialize<'de>,
    D: serde::Deserializer<'de>,
{
    Option::<T>::deserialize(deserializer).map(Some)
}

/// Allowed `users.cover_stack_style` values (DB CHECK holds the same set;
/// the web's `lib/cover-stack/variants.ts` defines the motion for each).
pub const COVER_STACK_STYLES: &[&str] = &["straight", "hand", "arc", "pile", "pickup"];

/// Range check for the reader display preferences (F6/F7). The bounds are
/// the reader's slider ranges and the DB CHECK constraints; checking here
/// turns a bad value into a 422 with the field named instead of a 500 from
/// the constraint. `None` when every present value is in range.
fn reader_display_range_error(req: &PreferencesReq) -> Option<&'static str> {
    if let Some(Some(v)) = req.reader_brightness
        && !(v.is_finite() && (0.5..=1.5).contains(&v))
    {
        return Some("reader_brightness must be between 0.5 and 1.5");
    }
    if let Some(Some(v)) = req.reader_sepia
        && !(v.is_finite() && (0.0..=1.0).contains(&v))
    {
        return Some("reader_sepia must be between 0 and 1");
    }
    if let Some(Some(v)) = req.reader_grayscale
        && !(0..=100).contains(&v)
    {
        return Some("reader_grayscale must be between 0 and 100");
    }
    if let Some(Some(v)) = req.reader_warmth
        && !(-50..=50).contains(&v)
    {
        return Some("reader_warmth must be between -50 and 50");
    }
    if let Some(Some(v)) = req.reader_contrast
        && !(50..=150).contains(&v)
    {
        return Some("reader_contrast must be between 50 and 150");
    }
    None
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LoginResp {
    pub user: MeResp,
}

// ───── Recovery DTOs (M4) ─────

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct RequestPasswordResetReq {
    pub email: String,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ResetPasswordReq {
    pub token: String,
    pub new_password: String,
    /// Optional second password field. The web form ships two `<input>`s
    /// for confirmation; submitting them as `new_password` + `confirm_password`
    /// lets the no-JS fallback validate parity server-side. Ignored when
    /// absent or equal.
    #[serde(default)]
    pub confirm_password: Option<String>,
}

#[derive(Debug, Deserialize, utoipa::ToSchema)]
pub struct ResendVerificationReq {
    pub email: String,
}

#[derive(Debug, Deserialize)]
pub struct VerifyEmailQuery {
    pub token: String,
}

/// Token TTLs live with the token format (`email_token::TokenPurpose::ttl`)
/// so the verifier can cap a token's expiry at what the issuer sets
/// (L-2): verify-email 24 h, reset-password 1 h.
const VERIFY_EMAIL_TTL: Duration = TokenPurpose::EmailVerification.ttl();
const PASSWORD_RESET_TTL: Duration = TokenPurpose::PasswordReset.ttl();
pub(crate) const EMAIL_CHANGE_TTL: Duration = TokenPurpose::EmailChange.ttl();

// ────────────── Handlers ──────────────

#[utoipa::path(
    operation_id = "local_register",    post,
    path = "/auth/local/register",
    request_body = RegisterReq,
    responses(
        (status = 201, body = LoginResp, description = "registration succeeded; session cookies set"),
        (status = 400, description = "validation error"),
        (status = 403, description = "registration closed"),
        (status = 409, description = "email already in use")
    )
)]
pub async fn register(
    State(app): State<AppState>,
    jar: CookieJar,
    Extension(ctx): Extension<RequestContext>,
    FormOrJson { data: req, format }: FormOrJson<RegisterReq>,
) -> impl IntoResponse {
    let safe_next = sanitize_next(req.next.as_deref());
    let fail = |status: StatusCode, code: &str, msg: &str| -> axum::response::Response {
        auth_failure_response(format, "/sign-in", safe_next.as_deref(), status, code, msg)
    };

    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return fail(StatusCode::NOT_FOUND, "not_found", "local auth disabled");
    }
    if !app.cfg().local_registration_open {
        return fail(
            StatusCode::FORBIDDEN,
            "auth.registration_closed",
            "Registration is closed",
        );
    }
    let email_lower = req.email.trim().to_lowercase();
    if !email_lower.contains('@') || email_lower.len() > 254 {
        return fail(StatusCode::BAD_REQUEST, "validation", "invalid email");
    }
    if req.password.len() < 12 {
        return fail(
            StatusCode::BAD_REQUEST,
            "validation",
            "password must be at least 12 characters",
        );
    }

    // Conflict check first; then hash; then INSERT — yes there's a TOCTOU race, but
    // the unique index on lower(email) is the real defense.
    if let Ok(Some(_)) = UserEntity::find()
        .filter(user::Column::Email.eq(email_lower.clone()))
        .one(&app.db)
        .await
    {
        return fail(StatusCode::CONFLICT, "conflict", "email already in use");
    }

    let hash = match password::hash_blocking(
        &req.password,
        app.secrets.pepper.as_ref(),
        app.cfg().password_hash_cost,
    )
    .await
    {
        Ok(h) => h,
        Err(e) => {
            tracing::error!(error = %e, "argon2 hash failed");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };

    let smtp_configured = app
        .cfg()
        .smtp_host
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let user_id = Uuid::now_v7();
    let now = chrono::Utc::now().fixed_offset();
    let display = req
        .display_name
        .clone()
        .unwrap_or_else(|| email_lower.split('@').next().unwrap_or("user").to_string());

    let txn = match app.db.begin().await {
        Ok(txn) => txn,
        Err(e) => {
            tracing::error!(error = %e, "register transaction begin failed");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    if let Err(e) = super::bootstrap::lock_first_admin_bootstrap(&txn).await {
        tracing::error!(error = %e, "first-admin bootstrap lock failed");
        return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }
    // First-user admin bootstrap (§12.8): if no users exist yet, this user becomes
    // admin and skips email verification. Count and insert happen under the same
    // transaction-level advisory lock so concurrent first signups cannot both win.
    let user_count = UserEntity::find().count(&txn).await.unwrap_or(1);
    let (role, state) = if user_count == 0 {
        tracing::warn!("first_admin_bootstrap: granting admin role to first user");
        (UserRole::Admin, UserState::Active)
    } else if smtp_configured {
        (UserRole::User, UserState::PendingVerification)
    } else {
        // No SMTP configured → no way to verify. Treat as active.
        (UserRole::User, UserState::Active)
    };

    let am = UserAM {
        id: Set(user_id),
        external_id: Set(format!("local:{}", user_id)),
        display_name: Set(display.clone()),
        email: Set(Some(email_lower.clone())),
        email_verified: Set(state == UserState::Active),
        password_hash: Set(Some(hash)),
        totp_secret: Set(None),
        state: Set(state),
        role: Set(role),
        token_version: Set(0),
        created_at: Set(now),
        updated_at: Set(now),
        last_login_at: Set(Some(now)),
        default_reading_direction: Set(None),
        default_fit_mode: Set(None),
        default_view_mode: Set(None),
        default_page_animation: Set(None),
        default_cover_solo: Set(true),
        theme: Set(None),
        accent_color: Set(None),
        density: Set(None),
        corner_radius: Set(None),
        motion: Set(None),
        keybinds: Set(serde_json::json!({})),
        activity_tracking_enabled: Set(true),
        timezone: Set("UTC".into()),
        reading_min_active_ms: Set(30_000),
        reading_min_pages: Set(3),
        reading_idle_ms: Set(180_000),
        language: Set("en".into()),
        exclude_from_aggregates: Set(false),
        show_marker_count: Set(false),
        opds_wtr_reorder: Set(true),
        opds_progress_glyphs: Set(true),
        max_rails_per_page: Set(12),
        cover_stack_style: Set("pickup".into()),
        effects: Set(serde_json::json!({})),
        onboarding_completed_at: Set(None),
        reader_brightness: Set(None),
        reader_sepia: Set(None),
        reader_grayscale: Set(None),
        reader_invert: Set(None),
        reader_warmth: Set(None),
        reader_contrast: Set(None),
        reader_zoom_persist: Set(None),
        reader_page_line: Set(None),
        count_specials_in_completeness: Set(false),
    };

    let inserted = match am.insert(&txn).await {
        Ok(m) => m,
        Err(e) => {
            tracing::error!(error = %e, "user insert failed");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    if let Err(e) = txn.commit().await {
        tracing::error!(error = %e, "register transaction commit failed");
        return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }

    if inserted.state == UserState::PendingVerification {
        // Mint a 24h verification token and send the welcome+verify email.
        // Token issuance / send failure is logged but doesn't fail the
        // register — the user can request a resend.
        if let Some(email_addr) = inserted.email.as_deref() {
            let tok = email_token::issue(
                TokenPurpose::EmailVerification,
                inserted.id,
                VERIFY_EMAIL_TTL,
                app.secrets.email_token_key.as_ref(),
            );
            let msg = templates::verify_email(&app.cfg().public_url, email_addr, &tok);
            if let Err(e) = app.send_email(msg).await {
                tracing::warn!(error = %e, user_id = %inserted.id, "verify-email send failed at register");
            }
        }
        return match format {
            ResponseFormat::Json => (
                StatusCode::ACCEPTED,
                Json(serde_json::json!({
                    "status": "pending_verification",
                    "message": "Check your email for a verification link"
                })),
            )
                .into_response(),
            // No-JS fallback: bounce back to /sign-in with the `pending`
            // banner. The email is not preserved in the URL — the
            // verification flow only needs the user to click the link in
            // the email they just received.
            ResponseFormat::Form => Redirect::to("/sign-in?pending=1").into_response(),
        };
    }

    // Active path: issue session & cookies.
    issue_session(
        &app,
        &inserted,
        jar,
        &ctx,
        StatusCode::CREATED,
        format,
        safe_next.as_deref(),
    )
    .await
}

#[utoipa::path(
    operation_id = "local_login",    post,
    path = "/auth/local/login",
    request_body = LoginReq,
    responses(
        (status = 200, body = LoginResp, description = "login succeeded; cookies set"),
        (status = 401, description = "invalid credentials")
    )
)]
pub async fn login(
    State(app): State<AppState>,
    jar: CookieJar,
    Extension(ctx): Extension<RequestContext>,
    FormOrJson { data: req, format }: FormOrJson<LoginReq>,
) -> impl IntoResponse {
    let safe_next = sanitize_next(req.next.as_deref());
    let fail = |status: StatusCode, code: &str, msg: &str| -> axum::response::Response {
        auth_failure_response(format, "/sign-in", safe_next.as_deref(), status, code, msg)
    };

    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return fail(StatusCode::NOT_FOUND, "not_found", "local auth disabled");
    }

    let email_lower = req.email.trim().to_lowercase();

    // Brute-force lockout check (§17.7 auth.failed bucket). Two axes:
    //   1. IP-keyed — catches one IP spraying many usernames.
    //   2. Email-keyed (Phase B B3) — catches many IPs (botnet /
    //      credential stuffing) targeting one account.
    // Either trip refuses the attempt outright, before any password
    // hashing, so a sustained attack can't keep the argon2 CPU pegged.
    if let Some(ip) = ctx.client_ip
        && let Ok(Some(retry)) = super::failed_auth::check_lockout_for(&app, ip).await
    {
        return match format {
            ResponseFormat::Json => super::failed_auth::lockout_response(retry),
            ResponseFormat::Form => Redirect::to(&redirect_with_error(
                "/sign-in",
                "auth.locked",
                "too many attempts; try again later",
                safe_next.as_deref(),
            ))
            .into_response(),
        };
    }
    if let Ok(Some(retry)) = super::failed_auth::check_lockout_for_email(&app, &email_lower).await {
        return match format {
            ResponseFormat::Json => super::failed_auth::lockout_response(retry),
            ResponseFormat::Form => Redirect::to(&redirect_with_error(
                "/sign-in",
                "auth.locked",
                "too many attempts; try again later",
                safe_next.as_deref(),
            ))
            .into_response(),
        };
    }

    // A lookup error (including a row whose `role` / `state` string is not
    // a known `UserRole` / `UserState`) is a 500, not "user not found": an
    // unreadable account must fail loudly rather than look like a typo.
    let user_row = match UserEntity::find()
        .filter(user::Column::Email.eq(email_lower.clone()))
        .one(&app.db)
        .await
    {
        Ok(row) => row,
        Err(e) => {
            tracing::error!(error = %e, "login user lookup failed");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };

    // The password is checked FIRST, for every account. An unknown address
    // or an account without a local password pays the same argon2 work
    // against a dummy hash (audit S-4: the old malformed dummy literal let
    // timing tell the cases apart), and a wrong password answers the one
    // generic 401 whatever the account's state. Only a caller who knows the
    // password learns that the account is disabled or unverified, so the
    // state codes can't be used to probe which addresses have accounts.
    let peppers = app.secrets.peppers();
    let stored = user_row.as_ref().and_then(|r| r.password_hash.clone());
    let verified = match stored.as_deref() {
        Some(stored) => password::verify_rotating_blocking(stored, &req.password, peppers).await,
        None => {
            password::dummy_verify_blocking(&req.password, peppers, app.cfg().password_hash_cost)
                .await
                .map(|()| password::Verified::No)
        }
    };
    // An unparsable stored hash is a non-match; a failed hashing task says
    // nothing about the password, so it is a 500 and is not charged to the
    // lockout.
    let verified = match verified {
        Ok(v) => v,
        Err(password::PasswordError::InvalidHash) => password::Verified::No,
        Err(e) => {
            tracing::error!(error = %e, "login password check failed");
            return fail(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    let row = match user_row {
        Some(row) if verified.ok() => row,
        row => {
            super::failed_auth::record_failure_for(&app, &ctx).await;
            super::failed_auth::record_failure_for_email(&app, &email_lower).await;
            // INFO-level reason so operators tailing logs can see WHY a
            // login failed without having to deduce it from the response
            // body (the 2026-05-16 prod incident took an extra hour because
            // every reject path returned an opaque "invalid credentials").
            // `no_local_password` is usually an OIDC-only user trying the
            // local form. Email is intentionally NOT logged.
            let reason = match (&row, &stored) {
                (None, _) => "user_not_found",
                (Some(_), None) => "no_local_password",
                (Some(_), Some(_)) => "wrong_password",
            };
            match &row {
                Some(r) => tracing::info!(reason, user_id = %r.id, "login rejected"),
                None => tracing::info!(reason, "login rejected"),
            }
            return fail(
                StatusCode::UNAUTHORIZED,
                "auth.invalid",
                "invalid credentials",
            );
        }
    };

    // Correct password: now the account state may be reported. These
    // attempts still count as failures, as they always have.
    if row.state == UserState::Disabled {
        super::failed_auth::record_failure_for(&app, &ctx).await;
        super::failed_auth::record_failure_for_email(&app, &email_lower).await;
        tracing::info!(reason = "account_disabled", user_id = %row.id, "login rejected");
        return fail(StatusCode::FORBIDDEN, "auth.disabled", "account disabled");
    }
    if row.state == UserState::PendingVerification {
        super::failed_auth::record_failure_for(&app, &ctx).await;
        super::failed_auth::record_failure_for_email(&app, &email_lower).await;
        tracing::info!(reason = "email_unverified", user_id = %row.id, "login rejected");
        return fail(
            StatusCode::FORBIDDEN,
            "auth.email_unverified",
            "verify your email first",
        );
    }

    // L-1 (WP-6.3): the hash only verified under `secrets/pepper.previous`
    // — rehash it under the current pepper now that we hold the plaintext,
    // so the user survives the eventual removal of the previous pepper.
    let rehashed = if verified == password::Verified::Previous {
        match password::hash_blocking(
            &req.password,
            app.secrets.pepper.as_ref(),
            app.cfg().password_hash_cost,
        )
        .await
        {
            Ok(h) => Some(h),
            Err(e) => {
                tracing::warn!(error = %e, user_id = %row.id, "pepper rehash failed");
                None
            }
        }
    } else {
        None
    };
    let did_rehash = rehashed.is_some();

    // Update last_login_at (best-effort), plus the rehashed password.
    let mut am = UserAM {
        id: Set(row.id),
        last_login_at: Set(Some(chrono::Utc::now().fixed_offset())),
        ..Default::default()
    };
    if let Some(h) = rehashed {
        am.password_hash = Set(Some(h));
    }
    match am.update(&app.db).await {
        Ok(_) if did_rehash => {
            metrics::counter!("folio_auth_pepper_rehash_total", "kind" => "user").increment(1);
            tracing::info!(user_id = %row.id, "password rehashed onto the current pepper");
        }
        Ok(_) => {}
        Err(e) if did_rehash => {
            tracing::warn!(error = %e, user_id = %row.id, "pepper rehash update failed");
        }
        Err(_) => {}
    }

    issue_session(
        &app,
        &row,
        jar,
        &ctx,
        StatusCode::OK,
        format,
        safe_next.as_deref(),
    )
    .await
}

/// How long after a rotation the token it replaced is still accepted, once.
///
/// A rotation commits before its response leaves the server; when that
/// response is lost the browser keeps the previous token. Within this
/// window `refresh` accepts that previous token a single time and retires
/// the current one (whose response was lost), so one token line stays
/// valid. A named constant, deliberately not a setting.
pub const REFRESH_GRACE: Duration = Duration::from_secs(60);

#[utoipa::path(
    operation_id = "local_refresh",    post,
    path = "/auth/refresh",
    responses(
        (status = 200, body = MeResp, description = "tokens rotated"),
        (status = 401, description = "refresh token invalid or revoked")
    )
)]
pub async fn refresh(
    State(app): State<AppState>,
    jar: CookieJar,
    Extension(ctx): Extension<RequestContext>,
) -> impl IntoResponse {
    let Some(rt_cookie) = jar.get(REFRESH_COOKIE).map(|c| c.value().to_owned()) else {
        return error(
            StatusCode::UNAUTHORIZED,
            "auth.required",
            "no refresh cookie",
        );
    };

    // The cookie value is a raw base64url-encoded 32-byte token (§17.2).
    let presented_hash = sha256_hex(&rt_cookie);
    let new_rt_raw = new_refresh_token_raw();
    let new_hash = sha256_hex(&new_rt_raw);
    let refresh_secs = app.cfg().refresh_ttl().as_secs_f64();
    let max_age_secs = app.cfg().session_max_age().as_secs_f64();

    let txn = match app.db.begin().await {
        Ok(t) => t,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal"),
    };

    // Rotation is ONE conditional statement: the WHERE re-checks the
    // presented hash under the row lock, so of two concurrent refreshes
    // carrying the same token exactly one matches the current hash; the
    // other re-evaluates against the rotated row. The new sliding expiry
    // never runs past the session's absolute age (`created_at + max_age`).
    //
    // Two ways to match (every other condition is shared):
    // - normal: the presented token is the current one. It becomes the
    //   remembered previous token, stamped with the rotation time.
    // - grace: the presented token is the remembered previous one and the
    //   last rotation is younger than `REFRESH_GRACE` (its response was
    //   probably lost). The previous hash is cleared, so the grace is
    //   single-use per rotation, and the current token is replaced, so the
    //   token whose response was lost is dead from here on.
    // SET expressions read the pre-update row, so the CASE sees the hash
    // that was current before this statement.
    let rotated = match sea_orm::ConnectionTrait::query_one_raw(
        &txn,
        sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Postgres,
            "UPDATE auth_sessions \
                SET previous_refresh_token_hash = \
                        CASE WHEN refresh_token_hash = $6 THEN refresh_token_hash END, \
                    refresh_rotated_at = now(), \
                    refresh_token_hash = $1, \
                    last_used_at = now(), \
                    expires_at = LEAST(now() + make_interval(secs => $2), \
                                       created_at + make_interval(secs => $3)), \
                    ip = COALESCE($4, ip), \
                    user_agent = COALESCE($5, user_agent) \
              WHERE (refresh_token_hash = $6 \
                     OR (previous_refresh_token_hash = $6 \
                         AND refresh_rotated_at > now() - make_interval(secs => $7))) \
                AND revoked_at IS NULL \
                AND expires_at > now() \
                AND created_at + make_interval(secs => $3) > now() \
          RETURNING id, user_id, created_at, \
                    previous_refresh_token_hash IS NULL AS via_grace",
            [
                new_hash.into(),
                refresh_secs.into(),
                max_age_secs.into(),
                ctx.ip_string().into(),
                ctx.user_agent.clone().into(),
                presented_hash.clone().into(),
                REFRESH_GRACE.as_secs_f64().into(),
            ],
        ),
    )
    .await
    {
        Ok(row) => row,
        Err(e) => {
            tracing::error!(error = %e, "refresh rotation failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    let Some(rotated) = rotated else {
        drop(txn);
        // Unknown, already rotated and outside the grace (a replay, a
        // previous token already used once, or a token older than the
        // previous one), revoked, expired, or past its absolute age.
        // The last case also marks the row revoked so it stops showing as a
        // live session. We can't tell which user an unknown hash belonged
        // to, so no sibling session is touched.
        revoke_if_past_max_age(&app.db, &presented_hash, max_age_secs).await;
        return error(
            StatusCode::UNAUTHORIZED,
            "auth.invalid",
            "refresh replay or expired",
        );
    };
    let (session_id, user_id, created_at, via_grace): (
        Uuid,
        Uuid,
        chrono::DateTime<chrono::FixedOffset>,
        bool,
    ) = match (
        rotated.try_get("", "id"),
        rotated.try_get("", "user_id"),
        rotated.try_get("", "created_at"),
        rotated.try_get("", "via_grace"),
    ) {
        (Ok(id), Ok(user_id), Ok(created_at), Ok(via_grace)) => {
            (id, user_id, created_at, via_grace)
        }
        _ => return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal"),
    };
    // What is left of the session's absolute age; the refresh cookie never
    // outlives it (see `finalize_session`).
    let remaining_age = crate::auth::cookies::remaining_session_age(
        created_at,
        app.cfg().session_max_age(),
        chrono::Utc::now(),
    );

    let user_row = match UserEntity::find()
        .filter(user::Column::Id.eq(user_id))
        .one(&txn)
        .await
    {
        Ok(Some(u)) => u,
        Ok(None) => return error(StatusCode::UNAUTHORIZED, "auth.invalid", "user gone"),
        Err(e) => {
            tracing::error!(error = %e, "refresh user lookup failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };

    // AUTH-2: an account that isn't `active` (disabled, or moved back to
    // pending_verification) must not rotate a live refresh token into a
    // fresh access token — the same state rule as `CurrentUser`. Returning
    // here — before `txn.commit()` — rolls back the rotation performed above,
    // so the session stops rather than advancing.
    if user_row.state != UserState::Active {
        return error(
            StatusCode::UNAUTHORIZED,
            "auth.invalid",
            "account not active",
        );
    }

    if txn.commit().await.is_err() {
        return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }
    if via_grace {
        tracing::info!(
            session_id = %session_id,
            user_id = %user_id,
            "refresh accepted the previous token within the grace window; \
             the token it had been rotated to is retired"
        );
    }

    // Refresh always replies JSON — the JS-side `useRefresh` driver is the
    // only caller, no form path exists.
    finalize_session(
        &app,
        &user_row,
        remaining_age,
        new_rt_raw,
        jar,
        StatusCode::OK,
        ResponseFormat::Json,
        None,
    )
}

/// Mark the session holding `presented_hash` (as its current or its
/// remembered previous token) revoked when it has outlived the absolute
/// session age. Called after a refused rotation; best-effort. Revoking a
/// session that can no longer refresh changes nothing but its listing.
async fn revoke_if_past_max_age(
    db: &sea_orm::DatabaseConnection,
    presented_hash: &str,
    max_age_secs: f64,
) {
    let res = sea_orm::ConnectionTrait::execute_raw(
        db,
        sea_orm::Statement::from_sql_and_values(
            sea_orm::DbBackend::Postgres,
            "UPDATE auth_sessions SET revoked_at = now() \
              WHERE (refresh_token_hash = $1 OR previous_refresh_token_hash = $1) \
                AND revoked_at IS NULL \
                AND created_at + make_interval(secs => $2) <= now()",
            [presented_hash.into(), max_age_secs.into()],
        ),
    )
    .await;
    match res {
        Ok(r) if r.rows_affected() > 0 => {
            tracing::info!("refresh refused: session past its maximum age; revoked");
        }
        Ok(_) => {}
        Err(e) => tracing::warn!(error = %e, "revoking an over-age session failed"),
    }
}

/// Revoke every non-revoked `auth_session` row for `user_id`, optionally
/// sparing the session whose refresh-token hash equals `keep_refresh_hash`
/// (so a self-serve password change keeps the active browser signed in while
/// cutting off every other device). Called on every `token_version` bump so a
/// stolen refresh token can't outlive a password change / reset / admin
/// disable — the `token_version` bump alone only stops *access* tokens, not
/// the refresh-token rotation (AUTH-1). Best-effort: a DB error is logged and
/// swallowed so it never blocks the primary mutation. Returns the count revoked.
///
/// The kept session also forgets its previous refresh token, so a copy of
/// that token cannot use the refresh grace window (`REFRESH_GRACE`) to take
/// over the one session the credential change left standing. That clear
/// runs FIRST, so on the caller's transaction it holds the kept row's lock
/// until commit: a grace refresh queued behind it re-checks against a NULL
/// previous hash and is refused. A grace refresh that committed before the
/// clear changed the kept row's current hash, so the clear matches nothing
/// and the revoke below (`refresh_token_hash <> keep`) takes that row too.
pub(crate) async fn revoke_sessions_for_user<C: sea_orm::ConnectionTrait>(
    db: &C,
    user_id: uuid::Uuid,
    keep_refresh_hash: Option<&str>,
) -> u64 {
    if let Some(h) = keep_refresh_hash {
        // Unconditional on the previous hash so the row is locked even when
        // it has none. Clearing only the previous hash keeps the row's CHECK
        // (`previous IS NULL OR rotated_at IS NOT NULL`) satisfied.
        let cleared = SessionEntity::update_many()
            .col_expr(
                auth_session::Column::PreviousRefreshTokenHash,
                sea_orm::sea_query::Expr::value(Option::<String>::None),
            )
            .filter(auth_session::Column::UserId.eq(user_id))
            .filter(auth_session::Column::RefreshTokenHash.eq(h))
            .filter(auth_session::Column::RevokedAt.is_null())
            .exec(db)
            .await;
        match cleared {
            Ok(r) if r.rows_affected == 1 => {}
            Ok(r) => {
                // The kept session rotated or was revoked meanwhile: nothing
                // is kept, and the revoke below ends whatever it became.
                tracing::info!(
                    user_id = %user_id,
                    matched = r.rows_affected,
                    "the session to keep changed before the credential change; not kept"
                );
            }
            Err(e) => {
                tracing::error!(error = %e, user_id = %user_id, "clearing the kept session's previous refresh token failed");
            }
        }
    }
    let mut q = SessionEntity::update_many()
        .col_expr(
            auth_session::Column::RevokedAt,
            sea_orm::sea_query::Expr::value(chrono::Utc::now().fixed_offset()),
        )
        .filter(auth_session::Column::UserId.eq(user_id))
        .filter(auth_session::Column::RevokedAt.is_null());
    if let Some(h) = keep_refresh_hash {
        q = q.filter(auth_session::Column::RefreshTokenHash.ne(h));
    }
    match q.exec(db).await {
        Ok(r) => r.rows_affected,
        Err(e) => {
            tracing::error!(error = %e, user_id = %user_id, "revoke_sessions_for_user failed");
            0
        }
    }
}

/// SQL for "a rotation recent enough for the refresh grace", on the
/// database clock (the clock that stamped `refresh_rotated_at`).
fn within_refresh_grace() -> sea_orm::sea_query::Expr {
    // Scoped: `ExprTrait::gt` would otherwise shadow `Iterator`/`Ord` methods.
    use sea_orm::sea_query::{Expr, ExprTrait};
    Expr::col((auth_session::Entity, auth_session::Column::RefreshRotatedAt)).gt(Expr::cust(
        format!("now() - make_interval(secs => {})", REFRESH_GRACE.as_secs()),
    ))
}

/// RP-initiated logout target for a `fetch()` caller. A fetch can't follow
/// the 302 itself: the IdP is another origin and sends no CORS headers, so
/// the browser rejects the redirected request and the IdP session survives.
/// The web app asks for JSON and navigates to `redirect_to` instead.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LogoutResp {
    pub redirect_to: String,
}

#[utoipa::path(
    operation_id = "local_logout",    post,
    path = "/auth/logout",
    responses(
        (status = 200, body = LogoutResp, description = "RP-initiated logout for a caller that sent `Accept: application/json` — navigate to `redirect_to`"),
        (status = 204, description = "session revoked, cookies cleared"),
        (status = 302, description = "RP-initiated logout — caller is redirected to the OIDC issuer's end_session_endpoint"),
    )
)]
pub async fn logout(
    State(app): State<AppState>,
    headers: axum::http::HeaderMap,
    jar: CookieJar,
) -> axum::response::Response {
    let wants_json = headers
        .get(axum::http::header::ACCEPT)
        .and_then(|h| h.to_str().ok())
        .is_some_and(|a| a.contains("application/json"));
    // Look up the session up-front so we can read `id_token_hint` before
    // revoking it. revoke_after has the same effect either way — the
    // refresh cookie is being cleared.
    let mut id_token_hint: Option<String> = None;
    let mut user_external_id: Option<String> = None;
    if let Some(rt) = jar.get(REFRESH_COOKIE).map(|c| c.value().to_owned()) {
        let presented_hash = sha256_hex(&rt);
        // The browser may still hold the previous token (its last refresh
        // response was lost); `refresh` would accept that one within
        // `REFRESH_GRACE`, so signing out with it must end the session too.
        let session_match = sea_orm::Condition::any()
            .add(auth_session::Column::RefreshTokenHash.eq(presented_hash.clone()))
            .add(
                sea_orm::Condition::all()
                    .add(auth_session::Column::PreviousRefreshTokenHash.eq(presented_hash.clone()))
                    .add(within_refresh_grace()),
            );
        if let Ok(Some(sess)) = SessionEntity::find()
            .filter(session_match.clone())
            .one(&app.db)
            .await
        {
            id_token_hint = sess.id_token_hint.clone();
            // Need the user's external_id to know whether RP-logout applies
            // and which issuer to ask. Cheap lookup; same row we just hit.
            if let Ok(Some(ext)) = UserEntity::find_by_id(sess.user_id)
                .select_only()
                .column(user::Column::ExternalId)
                .into_tuple::<String>()
                .one(&app.db)
                .await
            {
                user_external_id = Some(ext);
            }
        }
        let _ = SessionEntity::update_many()
            .col_expr(
                auth_session::Column::RevokedAt,
                sea_orm::sea_query::Expr::value(chrono::Utc::now().fixed_offset()),
            )
            .filter(session_match)
            .exec(&app.db)
            .await;
    }
    let cleared = cookies::clear_auth(jar);

    // RP-initiated logout (OIDC sessions only). If the session row was
    // born from an OIDC login AND the issuer publishes an
    // `end_session_endpoint`, redirect through it so the IdP also clears
    // its session and any other RPs federated through this account get
    // a single-sign-out chance. Falls back silently to 204 when we lack
    // a hint, when the discovery doc has no `end_session_endpoint`, or
    // when discovery itself errors.
    if let Some(hint) = id_token_hint
        && let Some(ext) = user_external_id
        && ext.starts_with("oidc:")
        && let Ok(entry) = super::oidc::discover_entry_pub(&app).await
        && let Some(end_session) = entry.end_session_endpoint
    {
        let post_logout = format!("{}/sign-in", app.cfg().public_url.trim_end_matches('/'));
        let mut url = match url::Url::parse(&end_session) {
            Ok(u) => u,
            Err(e) => {
                tracing::warn!(error = %e, %end_session, "end_session_endpoint parse failed");
                return (StatusCode::NO_CONTENT, cleared).into_response();
            }
        };
        url.query_pairs_mut()
            .append_pair("id_token_hint", &hint)
            .append_pair("post_logout_redirect_uri", &post_logout);
        if wants_json {
            let body = LogoutResp {
                redirect_to: url.into(),
            };
            return (StatusCode::OK, cleared, Json(body)).into_response();
        }
        return (cleared, axum::response::Redirect::to(url.as_str())).into_response();
    }

    (StatusCode::NO_CONTENT, cleared).into_response()
}

#[utoipa::path(
    operation_id = "local_me",    get,
    path = "/auth/me",
    responses(
        (status = 200, body = MeResp),
        (status = 401, description = "not authenticated")
    )
)]
pub async fn me(
    State(app): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
) -> impl IntoResponse {
    // Re-use the existing CSRF cookie value when one is already set.
    // Minting a fresh token on every /auth/me call creates a TOCTOU
    // race: TanStack staleTime-revalidates trigger background
    // /auth/me fetches that rotate the cookie *while* an unrelated
    // POST is in flight (the JS read its CSRF cookie value, the
    // browser then attaches the freshly-rotated cookie when the
    // request actually goes out → cookie ≠ header → 403). Tokens
    // still rotate on login / token_version bumps; the per-app-load
    // freshness is what the original comment cared about, and the
    // first /auth/me after a clean session still mints because no
    // cookie exists yet.
    let (csrf, set_cookie) = crate::auth::cookies::existing_or_new_csrf(&jar);

    // Re-fetch the row to pick up profile fields not carried on CurrentUser
    // (e.g. default_reading_direction, M4 reader prefs). Tolerate a transient
    // DB error by returning the prior shape with prefs at their defaults.
    let row = UserEntity::find_by_id(user.id)
        .one(&app.db)
        .await
        .ok()
        .flatten();

    let body = with_pending_email(
        &app.db,
        me_resp_from_parts(&user, csrf.clone(), row.as_ref()),
    )
    .await;
    let jar = if set_cookie {
        // The session row is not loaded here, so its remaining age is not
        // known: use the refresh lifetime. A CSRF cookie that outlives its
        // session only costs the sign-in page one refused resume.
        jar.add(csrf_cookie(csrf, me_csrf_max_age(&app)))
    } else {
        jar
    };
    (StatusCode::OK, jar, Json(body)).into_response()
}

/// CSRF cookie lifetime for handlers that don't load the session row
/// (`/auth/me`, preferences, account updates): the session's creation time
/// is not at hand, so the refresh lifetime stands in for its remaining age.
pub(crate) fn me_csrf_max_age(app: &AppState) -> Duration {
    crate::auth::cookies::csrf_max_age(app.cfg().access_ttl(), app.cfg().refresh_ttl(), None)
}

/// Most reader key bindings one user may save. The web keymap
/// (`web/lib/reader/keybinds.ts`, `KEYBIND_ACTIONS`) registers about 30
/// actions and a binding is keyed by action, so this leaves ample room
/// for new actions while bounding what one PATCH can store.
pub const MAX_KEYBINDS: usize = 128;
/// Longest action name or key combo in a binding. Real ones are a few
/// characters (`nextPage`, `Ctrl+Shift+ArrowLeft`).
pub const MAX_KEYBIND_LEN: usize = 64;

/// The `keybinds` object, checked for size after its shape.
#[derive(garde::Validate)]
struct KeybindsBounds<'a> {
    #[garde(custom(keybinds_within_bounds))]
    keybinds: &'a serde_json::Value,
}

fn keybinds_within_bounds(value: &&serde_json::Value, _: &()) -> garde::Result {
    let Some(map) = value.as_object() else {
        return Ok(());
    };
    if map.len() > MAX_KEYBINDS {
        return Err(garde::Error::new(format!(
            "at most {MAX_KEYBINDS} key bindings"
        )));
    }
    let too_long = |s: &str| s.chars().count() > MAX_KEYBIND_LEN;
    if map
        .iter()
        .any(|(action, key)| too_long(action) || key.as_str().is_some_and(too_long))
    {
        return Err(garde::Error::new(format!(
            "action names and key combos are at most {MAX_KEYBIND_LEN} characters"
        )));
    }
    Ok(())
}

/// `PATCH /me/preferences` — update the calling user's preferences.
/// Phase 3 only ships `default_reading_direction`. CSRF-checked by middleware
/// (cookie auth, unsafe verb).
#[utoipa::path(
    operation_id = "local_update_preferences",    patch,
    path = "/me/preferences",
    request_body = PreferencesReq,
    responses(
        (status = 200, body = MeResp),
        (status = 400, description = "validation error"),
        (status = 401, description = "not authenticated")
    )
)]
pub async fn update_preferences(
    State(app): State<AppState>,
    user: CurrentUser,
    jar: CookieJar,
    // Use `FormOrJson` instead of bare `Json` so serde deserialization
    // failures — including "unknown enum variant" on the typed
    // preference tokens — return the canonical
    // `{"error":{"code":"validation","message":...}}` envelope rather
    // than axum's default 422 text body. The form path is never used
    // here (the preferences UI is JS-only), but the extractor is the
    // cheapest way to get rejection-to-envelope mapping.
    FormOrJson { data: req, .. }: FormOrJson<PreferencesReq>,
) -> impl IntoResponse {
    // The seven token preferences (reading direction, fit/view mode,
    // page animation, theme, accent color, density) are typed enums on
    // `PreferencesReq` — serde rejects unknown variants at deserialize
    // time with a structured error before the handler runs. No manual
    // `matches!()` block needed.
    if let Some(kb) = req.keybinds.as_ref() {
        if !kb.is_object() {
            return error(
                StatusCode::UNPROCESSABLE_ENTITY,
                "validation",
                "keybinds must be an object",
            );
        }
        // Each value must be a string (key combo). Reject anything else early
        // so we never store a malformed binding the client can't render.
        if let Some(map) = kb.as_object() {
            for (action, key) in map {
                if !key.is_string() {
                    return error(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "validation",
                        &format!("keybinds.{action} must be a string"),
                    );
                }
            }
        }
        // Size bounds, as a field-level 422 (`error.details`).
        if let Err(report) = garde::Validate::validate(&KeybindsBounds { keybinds: kb }) {
            return crate::api::extractors::from_garde(&report);
        }
    }
    if let Some(tz) = req.timezone.as_deref()
        && tz.parse::<chrono_tz::Tz>().is_err()
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "timezone must be a valid IANA zone",
        );
    }
    if let Some(v) = req.reading_min_active_ms
        && !(1_000..=600_000).contains(&v)
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "reading_min_active_ms must be between 1000 and 600000",
        );
    }
    if let Some(v) = req.reading_min_pages
        && !(1..=200).contains(&v)
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "reading_min_pages must be between 1 and 200",
        );
    }
    if let Some(lang) = req.language.as_deref()
        && !SUPPORTED_LOCALES.contains(&lang)
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation.language",
            &format!("language must be one of: {}", SUPPORTED_LOCALES.join(", ")),
        );
    }
    if let Some(v) = req.reading_idle_ms
        && !(30_000..=1_800_000).contains(&v)
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "reading_idle_ms must be between 30000 and 1800000",
        );
    }
    if let Some(v) = req.max_rails_per_page
        && !(1..=50).contains(&v)
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "max_rails_per_page must be between 1 and 50",
        );
    }
    if let Some(msg) = reader_display_range_error(&req) {
        return error(StatusCode::UNPROCESSABLE_ENTITY, "validation", msg);
    }
    if let Some(style) = req.cover_stack_style.as_deref()
        && !COVER_STACK_STYLES.contains(&style)
    {
        return error(
            StatusCode::UNPROCESSABLE_ENTITY,
            "validation",
            "cover_stack_style must be one of straight, hand, arc, pile, pickup",
        );
    }

    let row = match UserEntity::find_by_id(user.id).one(&app.db).await {
        Ok(Some(r)) => r,
        _ => return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal"),
    };
    let merged_effects = req
        .effects
        .as_ref()
        .map(|patch| patch.apply(EffectPrefs::from_db(&row.effects)));
    let mut am: UserAM = row.into();
    // The typed-enum preference fields project back to DB-side `Option<String>`
    // via the enum's `as_str()` wire form. `Some(None)` clears the column
    // (sends NULL); `Some(Some(variant))` sets it.
    if let Some(v) = req.default_reading_direction {
        am.default_reading_direction = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.default_fit_mode {
        am.default_fit_mode = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.default_view_mode {
        am.default_view_mode = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.default_page_animation {
        am.default_page_animation = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.default_cover_solo {
        am.default_cover_solo = Set(v);
    }
    if let Some(v) = req.theme {
        am.theme = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.accent_color {
        am.accent_color = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.density {
        am.density = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.corner_radius {
        am.corner_radius = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.motion {
        am.motion = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.keybinds {
        am.keybinds = Set(v);
    }
    if let Some(v) = req.activity_tracking_enabled {
        am.activity_tracking_enabled = Set(v);
    }
    if let Some(v) = req.timezone {
        am.timezone = Set(v);
    }
    if let Some(v) = req.reading_min_active_ms {
        am.reading_min_active_ms = Set(v);
    }
    if let Some(v) = req.reading_min_pages {
        am.reading_min_pages = Set(v);
    }
    if let Some(v) = req.reading_idle_ms {
        am.reading_idle_ms = Set(v);
    }
    if let Some(v) = req.language.clone() {
        am.language = Set(v);
    }
    if let Some(v) = req.exclude_from_aggregates {
        am.exclude_from_aggregates = Set(v);
    }
    if let Some(v) = req.show_marker_count {
        am.show_marker_count = Set(v);
    }
    if let Some(v) = req.max_rails_per_page {
        am.max_rails_per_page = Set(v);
    }
    if let Some(v) = req.cover_stack_style.clone() {
        am.cover_stack_style = Set(v);
    }
    if let Some(merged) = merged_effects {
        am.effects = Set(serde_json::to_value(merged).unwrap_or_else(|_| serde_json::json!({})));
    }
    if let Some(done) = req.onboarding_completed {
        am.onboarding_completed_at = Set(done.then(|| chrono::Utc::now().fixed_offset()));
    }
    if let Some(v) = req.reader_brightness {
        am.reader_brightness = Set(v);
    }
    if let Some(v) = req.reader_sepia {
        am.reader_sepia = Set(v);
    }
    if let Some(v) = req.reader_grayscale {
        am.reader_grayscale = Set(v);
    }
    if let Some(v) = req.reader_invert {
        am.reader_invert = Set(v);
    }
    if let Some(v) = req.reader_warmth {
        am.reader_warmth = Set(v);
    }
    if let Some(v) = req.reader_contrast {
        am.reader_contrast = Set(v);
    }
    if let Some(v) = req.reader_zoom_persist {
        am.reader_zoom_persist = Set(v);
    }
    if let Some(v) = req.reader_page_line {
        am.reader_page_line = Set(v.map(|e| e.as_str().to_owned()));
    }
    if let Some(v) = req.count_specials_in_completeness {
        am.count_specials_in_completeness = Set(v);
    }
    am.updated_at = Set(chrono::Utc::now().fixed_offset());
    let updated = match am.update(&app.db).await {
        Ok(u) => u,
        Err(e) => {
            tracing::warn!(error = %e, "preferences update failed");
            return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };

    // Keep the caller's CSRF value (a new one would fail any request this
    // tab or another has in flight); only extend its lifetime.
    let (csrf, _) = crate::auth::cookies::existing_or_new_csrf(&jar);
    let body = with_pending_email(&app.db, me_resp_from_row(&updated, csrf.clone())).await;
    let mut jar = jar.add(csrf_cookie(csrf, me_csrf_max_age(&app)));
    // If the language preference changed, refresh `NEXT_LOCALE` so the next
    // navigation picks up the new locale immediately (no relog needed).
    if req.language.is_some() {
        jar = jar.add(crate::auth::cookies::locale_cookie(
            updated.language.clone(),
        ));
    }
    (StatusCode::OK, jar, Json(body)).into_response()
}

/// Locales the server will accept on `PATCH /me/preferences { language }`.
/// Mirrors `web/i18n/request.ts::SUPPORTED_LOCALES` — bump in lockstep
/// when adding a new locale.
const SUPPORTED_LOCALES: [&str; 1] = ["en"];

// ────────────── Recovery handlers (M4) ──────────────

/// `POST /auth/local/request-password-reset`
///
/// Always returns 204 — the response doesn't leak whether the email is on
/// file (otherwise the endpoint doubles as a user-enumeration oracle).
/// When the email maps to an active local account, a 1-hour reset token
/// is sent via the configured EmailSender.
#[utoipa::path(
    operation_id = "local_request_password_reset",    post,
    path = "/auth/local/request-password-reset",
    request_body = RequestPasswordResetReq,
    responses((status = 204, description = "request accepted (whether or not the email exists)"))
)]
pub async fn request_password_reset(
    State(app): State<AppState>,
    FormOrJson { data: req, format }: FormOrJson<RequestPasswordResetReq>,
) -> impl IntoResponse {
    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let email_lower = req.email.trim().to_lowercase();
    // Look up the user. If not found, or not a local user, or disabled,
    // fall through to the 204 — we don't want to leak account existence.
    let row = UserEntity::find()
        .filter(user::Column::Email.eq(email_lower.clone()))
        .one(&app.db)
        .await
        .ok()
        .flatten();
    if let Some(row) = row
        && row.state != UserState::Disabled
        && row.external_id.starts_with("local:")
        && let Some(addr) = row.email.as_deref()
    {
        let token_id = Uuid::now_v7();
        let tok = email_token::issue_password_reset(
            row.id,
            token_id,
            PASSWORD_RESET_TTL,
            app.secrets.email_token_key.as_ref(),
        );
        let reset_now = chrono::Utc::now();
        let expires_at = reset_now + chrono::Duration::seconds(PASSWORD_RESET_TTL.as_secs() as i64);
        let reset_row = PasswordResetUseAM {
            token_id: Set(token_id),
            user_id: Set(row.id),
            token_hash: Set(sha256_hex(&tok)),
            expires_at: Set(expires_at.fixed_offset()),
            consumed_at: Set(None),
            created_at: Set(reset_now.fixed_offset()),
        };
        if let Err(e) = reset_row.insert(&app.db).await {
            tracing::warn!(error = %e, user_id = %row.id, "password-reset token persist failed");
        } else {
            let msg = templates::password_reset(&app.cfg().public_url, addr, &tok);
            if let Err(e) = app.send_email(msg).await {
                tracing::warn!(error = %e, user_id = %row.id, "password-reset send failed");
            } else {
                tracing::info!(user_id = %row.id, "password-reset email sent");
            }
        }
    } else {
        // Don't log the email — log only the absence of a usable account.
        tracing::debug!("password-reset requested for unknown / non-local / disabled account");
    }
    match format {
        // JSON path keeps the 204 ("accepted; whether or not the email
        // matches an account is intentionally indistinguishable").
        ResponseFormat::Json => StatusCode::NO_CONTENT.into_response(),
        // Form path bounces back to /forgot-password with the same
        // anti-enumeration semantic — the page just shows the "check your
        // email" confirmation regardless.
        ResponseFormat::Form => Redirect::to("/forgot-password?sent=1").into_response(),
    }
}

/// `POST /auth/local/reset-password { token, new_password }`
///
/// Verifies the HMAC token, rehashes the new password, bumps
/// `token_version` (so every existing session for the user is
/// invalidated), and sends a confirmation email. Returns 204 on success.
#[utoipa::path(
    operation_id = "local_reset_password",    post,
    path = "/auth/local/reset-password",
    request_body = ResetPasswordReq,
    responses(
        (status = 204, description = "password reset; all other sessions revoked"),
        (status = 400, description = "token invalid, expired, or malformed"),
    )
)]
pub async fn reset_password(
    State(app): State<AppState>,
    FormOrJson { data: req, format }: FormOrJson<ResetPasswordReq>,
) -> impl IntoResponse {
    // The reset page POSTs the token in the body, so we redirect failures
    // back to the reset URL *with the token* so the user can retry on the
    // same page (only invalid-token cases bounce to forgot-password).
    let reset_target = format!(
        "/reset-password?token={}",
        urlencoding::encode(req.token.as_str())
    );
    let fail_at_reset = |status: StatusCode, code: &str, msg: &str| -> axum::response::Response {
        auth_failure_response(format, &reset_target, None, status, code, msg)
    };
    let fail_at_forgot = |status: StatusCode, code: &str, msg: &str| -> axum::response::Response {
        auth_failure_response(format, "/forgot-password", None, status, code, msg)
    };

    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return fail_at_reset(StatusCode::NOT_FOUND, "not_found", "local auth disabled");
    }
    if req.new_password.len() < 12 {
        return fail_at_reset(
            StatusCode::BAD_REQUEST,
            "validation",
            "password must be at least 12 characters",
        );
    }
    // Confirm-password parity (form fallback only — the JS path validates
    // before submit). If the field is present and doesn't match, reject.
    if let Some(confirm) = req.confirm_password.as_deref()
        && confirm != req.new_password
    {
        return fail_at_reset(
            StatusCode::BAD_REQUEST,
            "validation",
            "passwords do not match",
        );
    }
    let token_claims = match email_token::verify_claims(
        TokenPurpose::PasswordReset,
        &req.token,
        app.secrets.email_token_key.as_ref(),
    ) {
        Ok(claims) => claims,
        Err(e) => {
            tracing::info!(error = ?e, "reset-password token rejected");
            return fail_at_forgot(
                StatusCode::BAD_REQUEST,
                "auth.token_invalid",
                "reset link is invalid or expired",
            );
        }
    };
    let user_id = token_claims.user_id;
    let Some(token_id) = token_claims.token_id else {
        tracing::info!(user_id = %user_id, "reset-password token rejected: missing token id");
        return fail_at_forgot(
            StatusCode::BAD_REQUEST,
            "auth.token_invalid",
            "reset link is invalid or expired",
        );
    };

    let hash = match password::hash_blocking(
        &req.new_password,
        app.secrets.pepper.as_ref(),
        app.cfg().password_hash_cost,
    )
    .await
    {
        Ok(h) => h,
        Err(e) => {
            tracing::error!(error = %e, "argon2 hash failed during reset");
            return fail_at_reset(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    let token_hash = sha256_hex(&req.token);
    let txn = match app.db.begin().await {
        Ok(txn) => txn,
        Err(e) => {
            tracing::error!(error = %e, user_id = %user_id, "reset-password transaction begin failed");
            return fail_at_reset(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    let now = chrono::Utc::now().fixed_offset();
    let consumed = match PasswordResetUseEntity::update_many()
        .col_expr(
            password_reset_use::Column::ConsumedAt,
            sea_orm::sea_query::Expr::value(now),
        )
        .filter(password_reset_use::Column::TokenId.eq(token_id))
        .filter(password_reset_use::Column::UserId.eq(user_id))
        .filter(password_reset_use::Column::TokenHash.eq(token_hash))
        .filter(password_reset_use::Column::ConsumedAt.is_null())
        .filter(password_reset_use::Column::ExpiresAt.gt(now))
        .exec(&txn)
        .await
    {
        Ok(res) => res.rows_affected,
        Err(e) => {
            tracing::error!(error = %e, user_id = %user_id, token_id = %token_id, "reset-password token consume failed");
            return fail_at_reset(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
        }
    };
    if consumed != 1 {
        tracing::info!(user_id = %user_id, token_id = %token_id, "reset-password token replay or missing row");
        return fail_at_forgot(
            StatusCode::BAD_REQUEST,
            "auth.token_invalid",
            "reset link is invalid or expired",
        );
    }

    let row = match UserEntity::find_by_id(user_id).one(&txn).await {
        Ok(Some(r)) => r,
        _ => {
            return fail_at_forgot(
                StatusCode::BAD_REQUEST,
                "auth.token_invalid",
                "reset link is invalid or expired",
            );
        }
    };
    if row.state == UserState::Disabled || !row.external_id.starts_with("local:") {
        return fail_at_forgot(
            StatusCode::BAD_REQUEST,
            "auth.token_invalid",
            "reset link is invalid or expired",
        );
    }

    let mut am: UserAM = row.clone().into();
    am.password_hash = Set(Some(hash));
    am.token_version = Set(row.token_version + 1);
    am.updated_at = Set(now);
    if let Err(e) = am.update(&txn).await {
        tracing::error!(error = %e, user_id = %user_id, "reset-password update failed");
        return fail_at_reset(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }
    // AUTH-1: a reset (account recovery / compromise response) must invalidate
    // every existing session, not just access tokens via the token_version bump
    // above. Runs inside the same txn so revocation commits atomically with it.
    revoke_sessions_for_user(&txn, user_id, None).await;
    let _ = PasswordResetUseEntity::update_many()
        .col_expr(
            password_reset_use::Column::ConsumedAt,
            sea_orm::sea_query::Expr::value(now),
        )
        .filter(password_reset_use::Column::UserId.eq(user_id))
        .filter(password_reset_use::Column::ConsumedAt.is_null())
        .exec(&txn)
        .await;
    if let Err(e) = txn.commit().await {
        tracing::error!(error = %e, user_id = %user_id, "reset-password transaction commit failed");
        return fail_at_reset(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }

    // Best-effort confirmation email so a compromised user notices.
    if let Some(addr) = row.email.as_deref() {
        let confirm = templates::password_changed(&app.cfg().public_url, addr);
        if let Err(e) = app.send_email(confirm).await {
            tracing::warn!(error = %e, user_id = %user_id, "password-changed confirmation send failed");
        }
    }
    tracing::info!(user_id = %user_id, "password reset via email token");

    match format {
        ResponseFormat::Json => StatusCode::NO_CONTENT.into_response(),
        ResponseFormat::Form => Redirect::to("/sign-in?reset=1").into_response(),
    }
}

/// `GET /auth/local/verify-email?token=...`
///
/// Consumes a 24h verification token; on success flips
/// `state=pending_verification` → `active` and `email_verified=true`, then
/// 302s to `/sign-in?verified=1`. Re-clicking a still-valid token after
/// activation is a 302 to the same target (idempotent / harmless).
#[utoipa::path(
    operation_id = "local_verify_email",    get,
    path = "/auth/local/verify-email",
    responses(
        (status = 302, description = "redirect to /sign-in?verified=1"),
        (status = 400, description = "token invalid or expired"),
    )
)]
pub async fn verify_email(
    State(app): State<AppState>,
    Query(q): Query<VerifyEmailQuery>,
) -> impl IntoResponse {
    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return error(StatusCode::NOT_FOUND, "not_found", "local auth disabled");
    }
    let user_id = match email_token::verify(
        TokenPurpose::EmailVerification,
        &q.token,
        app.secrets.email_token_key.as_ref(),
    ) {
        Ok(uid) => uid,
        Err(e) => {
            tracing::info!(error = ?e, "verify-email token rejected");
            return error(
                StatusCode::BAD_REQUEST,
                "auth.token_invalid",
                "verification link is invalid or expired",
            );
        }
    };
    let row = match UserEntity::find_by_id(user_id).one(&app.db).await {
        Ok(Some(r)) => r,
        _ => {
            return error(
                StatusCode::BAD_REQUEST,
                "auth.token_invalid",
                "verification link is invalid or expired",
            );
        }
    };
    if row.state == UserState::Active {
        // Idempotent re-click — just bounce to sign-in.
        return Redirect::to("/sign-in?verified=1").into_response();
    }
    if row.state != UserState::PendingVerification {
        return error(
            StatusCode::BAD_REQUEST,
            "auth.token_invalid",
            "verification link is invalid or expired",
        );
    }
    let mut am: UserAM = row.clone().into();
    am.state = Set(UserState::Active);
    am.email_verified = Set(true);
    am.updated_at = Set(chrono::Utc::now().fixed_offset());
    if let Err(e) = am.update(&app.db).await {
        tracing::error!(error = %e, user_id = %user_id, "verify-email update failed");
        return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }
    tracing::info!(user_id = %user_id, "email verified");
    Redirect::to("/sign-in?verified=1").into_response()
}

/// `POST /auth/local/resend-verification { email }`
///
/// Always 204 (no enumeration). Sends a fresh 24h token only when the
/// account exists, is local, and is `pending_verification`.
#[utoipa::path(
    operation_id = "local_resend_verification",    post,
    path = "/auth/local/resend-verification",
    request_body = ResendVerificationReq,
    responses((status = 204, description = "request accepted (whether or not the email exists)"))
)]
pub async fn resend_verification(
    State(app): State<AppState>,
    Json(req): Json<ResendVerificationReq>,
) -> impl IntoResponse {
    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return StatusCode::NOT_FOUND.into_response();
    }
    let email_lower = req.email.trim().to_lowercase();
    let row = UserEntity::find()
        .filter(user::Column::Email.eq(email_lower))
        .one(&app.db)
        .await
        .ok()
        .flatten();
    if let Some(row) = row
        && row.state == UserState::PendingVerification
        && row.external_id.starts_with("local:")
        && let Some(addr) = row.email.as_deref()
    {
        let tok = email_token::issue(
            TokenPurpose::EmailVerification,
            row.id,
            VERIFY_EMAIL_TTL,
            app.secrets.email_token_key.as_ref(),
        );
        let msg = templates::verify_email(&app.cfg().public_url, addr, &tok);
        if let Err(e) = app.send_email(msg).await {
            tracing::warn!(error = %e, user_id = %row.id, "resend-verification send failed");
        } else {
            tracing::info!(user_id = %row.id, "verify-email resent");
        }
    }
    StatusCode::NO_CONTENT.into_response()
}

/// Where `confirm-email-change` sends the browser. The settings page reads
/// the query and shows the outcome.
const EMAIL_CHANGE_DONE: &str = "/settings/account?email_change=confirmed";
/// Confirmed, and no session of the account survived (the link was opened
/// in a browser not signed in to it).
const EMAIL_CHANGE_DONE_SIGNED_OUT: &str = "/settings/account?email_change=confirmed_signed_out";
const EMAIL_CHANGE_INVALID: &str = "/settings/account?email_change=invalid";
const EMAIL_CHANGE_TAKEN: &str = "/settings/account?email_change=taken";

/// `GET /auth/local/confirm-email-change?token=...`
///
/// Opens the link `PATCH /me/account` mailed to a new address. The token
/// must match an unconsumed, unexpired `email_change_requests` row of the
/// same user, made under the account's current `token_version` (a
/// credential change since voids it: the row is expired), and the address
/// must still be free. Then, in one transaction: `users.email` = the new
/// address, `email_verified = true`, `token_version` bumped, the row
/// consumed, and every refresh session revoked except the opening
/// browser's, kept only when it belongs to the same user. Always answers
/// with a redirect to `/settings/account` carrying
/// `email_change=confirmed|confirmed_signed_out|invalid|taken`.
#[utoipa::path(
    operation_id = "local_confirm_email_change",    get,
    path = "/auth/local/confirm-email-change",
    params(("token" = String, Query, description = "token from the confirmation email")),
    responses(
        (status = 303, description = "redirect to /settings/account?email_change=confirmed (the opening browser's session of this account kept), =confirmed_signed_out (no session of the account kept), =invalid or =taken"),
    )
)]
pub async fn confirm_email_change(
    State(app): State<AppState>,
    jar: CookieJar,
    Extension(ctx): Extension<RequestContext>,
    Query(q): Query<VerifyEmailQuery>,
) -> impl IntoResponse {
    let invalid = || Redirect::to(EMAIL_CHANGE_INVALID).into_response();
    if !matches!(app.cfg().auth_mode, AuthMode::Local | AuthMode::Both) {
        return invalid();
    }
    let claims = match email_token::verify_claims(
        TokenPurpose::EmailChange,
        &q.token,
        app.secrets.email_token_key.as_ref(),
    ) {
        Ok(c) => c,
        Err(e) => {
            tracing::info!(error = ?e, "email-change token rejected");
            return invalid();
        }
    };
    let user_id = claims.user_id;
    let Some(token_id) = claims.token_id else {
        return invalid();
    };

    let txn = match app.db.begin().await {
        Ok(t) => t,
        Err(e) => {
            tracing::error!(error = %e, "email-change transaction begin failed");
            return invalid();
        }
    };
    let now = chrono::Utc::now().fixed_offset();
    // Lock order: the user row first, then the request, the same order
    // `PATCH /me/account` takes, so the two never deadlock.
    let row = match UserEntity::find_by_id(user_id)
        .lock_exclusive()
        .one(&txn)
        .await
    {
        Ok(Some(r)) if r.external_id.starts_with("local:") && r.state != UserState::Disabled => r,
        Ok(_) => return invalid(),
        Err(e) => {
            tracing::error!(error = %e, "email-change user lookup failed");
            return invalid();
        }
    };
    let request = match EmailChangeEntity::find_by_id(token_id)
        .filter(email_change_request::Column::UserId.eq(user_id))
        .filter(email_change_request::Column::TokenHash.eq(sha256_hex(&q.token)))
        .filter(email_change_request::Column::ConsumedAt.is_null())
        .filter(email_change_request::Column::ExpiresAt.gt(now))
        .lock_exclusive()
        .one(&txn)
        .await
    {
        Ok(Some(r)) => r,
        Ok(None) => {
            tracing::info!(user_id = %user_id, token_id = %token_id, "email-change link reused, expired, replaced or unknown");
            return invalid();
        }
        Err(e) => {
            tracing::error!(error = %e, "email-change request lookup failed");
            return invalid();
        }
    };
    // The account's credentials changed since the request (password change
    // or reset, sign-out-everywhere, admin disable): the request is void.
    // The row is expired, not deleted, so its hourly count survives.
    if request.token_version != row.token_version {
        tracing::info!(user_id = %user_id, "email-change link outlived a credential change");
        let mut void: email_change_request::ActiveModel = request.into();
        void.expires_at = Set(now);
        if let Err(e) = void.update(&txn).await {
            tracing::error!(error = %e, user_id = %user_id, "email-change stale request void failed");
            return invalid();
        }
        if let Err(e) = txn.commit().await {
            tracing::error!(error = %e, user_id = %user_id, "email-change stale request commit failed");
        }
        return invalid();
    }
    // The address may have been taken since the request was made.
    match crate::api::account::email_in_use_by_other(&txn, &request.new_email, user_id).await {
        Ok(false) => {}
        Ok(true) => {
            tracing::info!(user_id = %user_id, "email-change target address taken meanwhile");
            return Redirect::to(EMAIL_CHANGE_TAKEN).into_response();
        }
        Err(e) => {
            tracing::error!(error = %e, "email-change uniqueness check failed");
            return invalid();
        }
    }

    let mut am: UserAM = row.clone().into();
    am.email = Set(Some(request.new_email.clone()));
    am.email_verified = Set(true);
    am.token_version = Set(row.token_version + 1);
    am.updated_at = Set(now);
    if let Err(e) = am.update(&txn).await {
        // The unique index on lower(email) is the last line against a race;
        // any other failure is not the address's fault.
        if crate::api::account::is_unique_violation(&e) {
            tracing::info!(user_id = %user_id, "email-change target address taken (unique index)");
            return Redirect::to(EMAIL_CHANGE_TAKEN).into_response();
        }
        tracing::error!(error = %e, user_id = %user_id, "email-change user update failed");
        return invalid();
    }
    let new_email = request.new_email.clone();
    let mut consumed: email_change_request::ActiveModel = request.into();
    consumed.consumed_at = Set(Some(now));
    if let Err(e) = consumed.update(&txn).await {
        tracing::error!(error = %e, user_id = %user_id, "email-change consume failed");
        return invalid();
    }
    // As a password change does, revoke every other refresh session. The
    // browser opening the link keeps its own only when that session belongs
    // to this user; a browser without one, or signed in as someone else,
    // keeps nothing of this user's (and the other account is untouched).
    let keep = match jar.get(REFRESH_COOKIE).map(|c| sha256_hex(c.value())) {
        Some(hash) => match SessionEntity::find()
            .filter(auth_session::Column::RefreshTokenHash.eq(hash.clone()))
            .filter(auth_session::Column::UserId.eq(user_id))
            .filter(auth_session::Column::RevokedAt.is_null())
            .one(&txn)
            .await
        {
            Ok(Some(_)) => Some(hash),
            Ok(None) => None,
            Err(e) => {
                tracing::error!(error = %e, user_id = %user_id, "email-change session lookup failed");
                return invalid();
            }
        },
        None => None,
    };
    revoke_sessions_for_user(&txn, user_id, keep.as_deref()).await;
    if let Err(e) = crate::audit::record_in(
        &txn,
        crate::audit::AuditEntry {
            actor_id: user_id,
            action: "user.account.email_change.confirm",
            target_type: Some("user"),
            target_id: Some(user_id.to_string()),
            payload: serde_json::json!({
                "email": new_email,
                "previous_email": row.email,
                "email_verified": true,
                "kept_opening_session": keep.is_some(),
            }),
            ip: ctx.ip_string(),
            user_agent: ctx.user_agent.clone(),
        },
    )
    .await
    {
        tracing::error!(error = %e, user_id = %user_id, "email-change audit write failed");
        return invalid();
    }
    if let Err(e) = txn.commit().await {
        tracing::error!(error = %e, user_id = %user_id, "email-change commit failed");
        return invalid();
    }
    tracing::info!(user_id = %user_id, kept_session = keep.is_some(), "email change confirmed");
    if keep.is_some() {
        Redirect::to(EMAIL_CHANGE_DONE).into_response()
    } else {
        Redirect::to(EMAIL_CHANGE_DONE_SIGNED_OUT).into_response()
    }
}

/// True when the request's link would still work: unconsumed, unexpired,
/// and made under the account's current `token_version` (a password change
/// or reset, sign-out-everywhere or admin disable since then voids it).
pub(crate) fn request_is_live(
    r: &email_change_request::Model,
    user_token_version: i64,
    now: chrono::DateTime<chrono::FixedOffset>,
) -> bool {
    r.consumed_at.is_none() && r.expires_at > now && r.token_version == user_token_version
}

/// The unconfirmed address of the user's pending email change, if its link
/// would still work ([`request_is_live`]).
pub(crate) async fn pending_email_change<C: sea_orm::ConnectionTrait>(
    db: &C,
    user_id: Uuid,
) -> Option<String> {
    let token_version: i64 = UserEntity::find_by_id(user_id)
        .select_only()
        .column(user::Column::TokenVersion)
        .into_tuple()
        .one(db)
        .await
        .ok()
        .flatten()?;
    EmailChangeEntity::find()
        .filter(email_change_request::Column::UserId.eq(user_id))
        .one(db)
        .await
        .ok()
        .flatten()
        .filter(|r| request_is_live(r, token_version, chrono::Utc::now().fixed_offset()))
        .map(|r| r.new_email)
}

/// `resp` with `pending_email` filled from `email_change_requests`.
pub(crate) async fn with_pending_email<C: sea_orm::ConnectionTrait>(
    db: &C,
    mut resp: MeResp,
) -> MeResp {
    if let Ok(id) = Uuid::parse_str(&resp.id) {
        resp.pending_email = pending_email_change(db, id).await;
    }
    resp
}

// ────────────── Helpers ──────────────

/// Validate a `next` redirect target through the same allowlist used by OIDC
/// (`is_safe_redirect_target`). Returns `Some(_)` only for in-app, absolute
/// paths with no protocol escape vectors. Trims whitespace first so a
/// stray newline in a copy-pasted form value doesn't make it through.
fn sanitize_next(next: Option<&str>) -> Option<String> {
    next.map(str::trim)
        .filter(|s| !s.is_empty())
        .filter(|s| crate::auth::oidc::is_safe_redirect_target(s))
        .map(str::to_owned)
}

/// Build the response for an auth-handler failure: JSON envelope on the
/// JSON path, 303 → `<base>?error=&message=&next=` on the form path.
/// Centralized so every early-return shares the same shape.
fn auth_failure_response(
    format: ResponseFormat,
    base: &str,
    next: Option<&str>,
    status: StatusCode,
    code: &str,
    message: &str,
) -> axum::response::Response {
    match format {
        ResponseFormat::Json => error(status, code, message),
        ResponseFormat::Form => {
            Redirect::to(&redirect_with_error(base, code, message, next)).into_response()
        }
    }
}

async fn issue_session(
    app: &AppState,
    user_row: &user::Model,
    jar: CookieJar,
    ctx: &RequestContext,
    success_status: StatusCode,
    format: ResponseFormat,
    redirect_to: Option<&str>,
) -> axum::response::Response {
    let session_id = Uuid::now_v7();
    let raw_rt = new_refresh_token_raw();
    let hash = sha256_hex(&raw_rt);
    let now = chrono::Utc::now();
    let lifetime = app.cfg().refresh_ttl().min(app.cfg().session_max_age());
    let expires = now
        .checked_add_signed(crate::auth::cookies::chrono_delta(lifetime))
        .unwrap_or(chrono::DateTime::<chrono::Utc>::MAX_UTC);

    let am = SessionAM {
        id: Set(session_id),
        user_id: Set(user_row.id),
        refresh_token_hash: Set(hash),
        previous_refresh_token_hash: Set(None),
        refresh_rotated_at: Set(None),
        created_at: Set(now.fixed_offset()),
        last_used_at: Set(now.fixed_offset()),
        expires_at: Set(expires.fixed_offset()),
        user_agent: Set(ctx.user_agent.clone()),
        ip: Set(ctx.ip_string()),
        revoked_at: Set(None),
        // Local sessions never participate in RP-initiated logout.
        id_token_hint: Set(None),
    };
    if let Err(e) = am.insert(&app.db).await {
        tracing::error!(error = %e, "auth_session insert failed");
        return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal");
    }

    finalize_session(
        app,
        user_row,
        app.cfg().session_max_age(),
        raw_rt,
        jar,
        success_status,
        format,
        redirect_to,
    )
}

/// Mint the access token and set the session cookies. `remaining_age` is
/// what is left of the session's absolute age: the refresh cookie gets the
/// refresh TTL clamped to it (never below one second, since the row was
/// just accepted), the CSRF cookie [`csrf_max_age`] of it.
#[expect(clippy::too_many_arguments)]
fn finalize_session(
    app: &AppState,
    user_row: &user::Model,
    remaining_age: Duration,
    raw_rt: String,
    jar: CookieJar,
    success_status: StatusCode,
    format: ResponseFormat,
    redirect_to: Option<&str>,
) -> axum::response::Response {
    let keys = &app.jwt_keys;

    let access_ttl = app.cfg().access_ttl();
    let refresh_ttl = app.cfg().refresh_ttl();
    let refresh_lifetime = refresh_ttl.min(remaining_age).max(Duration::from_secs(1));
    let csrf_lifetime =
        crate::auth::cookies::csrf_max_age(access_ttl, refresh_ttl, Some(remaining_age));
    let access_exp = chrono::Utc::now()
        .timestamp()
        .saturating_add(crate::auth::cookies::secs_i64(access_ttl));
    let access = match keys.issue_access(
        user_row.id,
        user_row.role.as_str(),
        user_row.token_version,
        crate::auth::cookies::chrono_delta(access_ttl),
    ) {
        Ok(t) => t,
        Err(_) => return error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal"),
    };

    // Refresh token is a raw 32-byte random value (§17.2). Cookie value = raw,
    // DB column = sha256(raw). Single-use rotation by hash compare.
    let cookie_rt = raw_rt;

    let csrf = new_csrf_token();

    let body = LoginResp {
        user: me_resp_from_row(user_row, csrf.clone()),
    };

    let jar = jar
        .add(session_cookie(access, access_ttl))
        // Readable expiry of that access token, so the web client can
        // refresh before it lapses.
        .add(crate::auth::cookies::access_exp_cookie(
            access_exp, access_ttl,
        ))
        .add(refresh_cookie(cookie_rt, refresh_lifetime))
        // The CSRF cookie lives as long as the refresh cookie, not the
        // access cookie: `/auth/refresh` itself needs it, so tying it to the
        // short access TTL would make the silent refresh fail with 403.
        .add(csrf_cookie(csrf, csrf_lifetime))
        // Mirror the user's stored language onto `NEXT_LOCALE` so next-intl
        // picks it up on the next nav. Authenticated locale wins over any
        // pre-existing `Accept-Language`-derived cookie value.
        .add(crate::auth::cookies::locale_cookie(
            user_row.language.clone(),
        ));

    match format {
        ResponseFormat::Json => (success_status, jar, Json(body)).into_response(),
        ResponseFormat::Form => {
            // Progressive-enhancement happy path: 303 → validated `next` or
            // `/`. `Redirect::to` already sets 303 See Other, which is the
            // POST-redirect-GET status we want — the browser follows with
            // GET, picking up the cookies on the way.
            let target = redirect_to.unwrap_or("/");
            (jar, Redirect::to(target)).into_response()
        }
    }
}

/// Whether the account signs in with a Folio password: a `local:` account
/// with a stored hash. Drives `MeResp.password_editable`, and `DELETE /me`
/// re-authenticates with the password exactly when this holds — the web
/// dialog picks its input from that flag, so the two must never disagree.
pub(crate) fn has_local_password(row: &user::Model) -> bool {
    row.external_id.starts_with("local:") && row.password_hash.is_some()
}

/// Build a `MeResp` from a fully-loaded user row. Used by login, refresh,
/// and the preferences PATCH so the response shape stays consistent.
pub(crate) fn me_resp_from_row(row: &user::Model, csrf_token: String) -> MeResp {
    let is_local = row.external_id.starts_with("local:");
    MeResp {
        id: row.id.to_string(),
        email: row.email.clone(),
        email_editable: is_local,
        // Filled by `with_pending_email` on the responses that need it.
        pending_email: None,
        password_editable: has_local_password(row),
        display_name: row.display_name.clone(),
        role: row.role,
        csrf_token,
        default_reading_direction: opt_from_db(row.default_reading_direction.as_deref()),
        default_fit_mode: opt_from_db(row.default_fit_mode.as_deref()),
        default_view_mode: opt_from_db(row.default_view_mode.as_deref()),
        default_page_animation: opt_from_db(row.default_page_animation.as_deref()),
        default_cover_solo: row.default_cover_solo,
        theme: opt_from_db(row.theme.as_deref()),
        accent_color: opt_from_db(row.accent_color.as_deref()),
        density: opt_from_db(row.density.as_deref()),
        corner_radius: opt_from_db(row.corner_radius.as_deref()),
        motion: opt_from_db(row.motion.as_deref()),
        keybinds: row.keybinds.clone(),
        activity_tracking_enabled: row.activity_tracking_enabled,
        timezone: row.timezone.clone(),
        reading_min_active_ms: row.reading_min_active_ms,
        reading_min_pages: row.reading_min_pages,
        reading_idle_ms: row.reading_idle_ms,
        language: row.language.clone(),
        exclude_from_aggregates: row.exclude_from_aggregates,
        show_marker_count: row.show_marker_count,
        max_rails_per_page: row.max_rails_per_page,
        cover_stack_style: row.cover_stack_style.clone(),
        effects: EffectPrefs::from_db(&row.effects),
        onboarding_completed_at: row.onboarding_completed_at,
        reader_brightness: row.reader_brightness,
        reader_sepia: row.reader_sepia,
        reader_grayscale: row.reader_grayscale,
        reader_invert: row.reader_invert,
        reader_warmth: row.reader_warmth,
        reader_contrast: row.reader_contrast,
        reader_zoom_persist: row.reader_zoom_persist,
        reader_page_line: opt_from_db(row.reader_page_line.as_deref()),
        count_specials_in_completeness: row.count_specials_in_completeness,
    }
}

/// Build a `MeResp` from the auth extractor + an optionally re-fetched row.
/// `/auth/me` uses this — when the row is missing (transient DB blip) the
/// preference fields fall back to defaults so the client still hydrates.
fn me_resp_from_parts(user: &CurrentUser, csrf_token: String, row: Option<&user::Model>) -> MeResp {
    if let Some(row) = row {
        me_resp_from_row(row, csrf_token)
    } else {
        MeResp {
            id: user.id.to_string(),
            email: user.email.clone(),
            email_editable: true,
            pending_email: None,
            password_editable: true,
            display_name: user.display_name.clone(),
            role: user.role,
            csrf_token,
            default_reading_direction: None,
            default_fit_mode: None,
            default_view_mode: None,
            default_page_animation: None,
            default_cover_solo: true,
            theme: None,
            accent_color: None,
            density: None,
            corner_radius: None,
            motion: None,
            keybinds: serde_json::json!({}),
            activity_tracking_enabled: true,
            timezone: "UTC".into(),
            reading_min_active_ms: 30_000,
            reading_min_pages: 3,
            reading_idle_ms: 180_000,
            language: "en".into(),
            exclude_from_aggregates: false,
            show_marker_count: false,
            max_rails_per_page: 12,
            cover_stack_style: "pickup".into(),
            effects: EffectPrefs::default(),
            onboarding_completed_at: None,
            reader_brightness: None,
            reader_sepia: None,
            reader_grayscale: None,
            reader_invert: None,
            reader_warmth: None,
            reader_contrast: None,
            reader_zoom_persist: None,
            reader_page_line: None,
            count_specials_in_completeness: false,
        }
    }
}

fn error(status: StatusCode, code: &str, message: &str) -> axum::response::Response {
    crate::api::error(status, code, message)
}
