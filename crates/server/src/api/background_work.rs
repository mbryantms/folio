//! `GET /admin/background-work` — one snapshot of everything the server is
//! doing in the background, across libraries and job types.
//!
//! Before this, the pieces lived on separate surfaces: scan progress on each
//! library's Live scan page, thumbnail progress on its Thumbnails sub-tab,
//! the per-queue counts on `/admin/queue`, scan-all on the scan dashboard.
//! An operator with 16k queued jobs had to visit every library to learn what
//! they were. This endpoint joins them so the header pill, the dashboard and
//! the Background work page all read the same numbers:
//!
//! - **per library**: the active scan run (queued or running, with its
//!   persisted progress), cover-thumbnail readiness from the issue rows,
//!   this process's thumbnail jobs by state, and content-hash backlog;
//! - **per queue**: waiting / retry-delayed / held-by-a-worker / dead;
//! - **metadata batches** still running or waiting on provider quota;
//! - **tasks** spawned outside the queues (deep validation, reading-list
//!   rematch), from a process-local registry. A deep validation also owns
//!   a `scan_runs` row; it lists here, never as a scan, and reads stalled
//!   once no task in this process owns the row;
//! - **sidecar re-emit runs** (library-wide sidecar rewrites) that are live
//!   or finished in the last day, with their counts.
//!
//! Page-strip readiness is deliberately absent: it is counted from files on
//! disk (one stat per page), too slow for a polled cross-library snapshot.
//! It stays on the per-library `thumbnails-status` endpoint.
//!
//! Read-only admin GET → allowlisted in the audit-check tool.

use axum::{Json, extract::State, http::StatusCode, response::IntoResponse};
use entity::library;
use entity::scan_run::{self, ScanRunKind, ScanRunState};
use sea_orm::{
    ColumnTrait, ConnectionTrait, DbErr, EntityTrait, FromQueryResult, QueryFilter, QueryOrder,
    Statement,
};
use serde::Serialize;
use std::collections::HashMap;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use super::admin_thumbs::{ThumbJobCounts, thumbnail_job_counts_by_library};
use super::error;
use crate::auth::RequireAdmin;
use crate::library::scanner::process::HASH_ALGORITHM_PENDING;
use crate::library::thumbnails::THUMBNAIL_VERSION;
use crate::state::AppState;
use server_macros::handler;

pub fn routes() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(background_work))
}

/// Server-wide roll-up of [`BackgroundWorkView`].
#[derive(Debug, Default, Serialize, utoipa::ToSchema)]
pub struct BackgroundWorkTotals {
    /// Scan runs executing (library, series or issue; deep validations
    /// count under `tasks`).
    pub scans_running: i64,
    /// Scan runs accepted but not started.
    pub scans_queued: i64,
    /// Unfinished scan runs with no job behind them (see
    /// [`ActiveScanView::stalled`]); not counted in the two above.
    pub scans_stalled: i64,
    /// Issues that still have cover work (thumbnail or perceptual hash).
    pub covers_remaining: i64,
    /// Issues whose content hash is still to compute.
    pub hash_pending: i64,
    /// Unfinished jobs across every queue.
    pub jobs_outstanding: i64,
    /// Of `jobs_outstanding`, jobs a worker has fetched.
    pub jobs_in_flight: i64,
    /// Jobs that exhausted their retries.
    pub jobs_dead: i64,
    /// Unfinished thumbnail jobs (cover + page-strip), server-wide.
    pub thumbs_outstanding: i64,
    /// Thumbnail jobs finished per minute over the last two minutes;
    /// `None` when too few have finished to measure.
    pub thumbs_per_min: Option<f64>,
    /// `thumbs_outstanding` at the current rate, in seconds.
    pub thumbs_eta_secs: Option<u64>,
    /// `true` when anything above is in progress. Dead jobs, stalled runs
    /// and work nobody has queued (`covers_remaining`, `hash_pending`) do
    /// not count.
    pub busy: bool,
}

/// A library's scan run that has not finished.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct ActiveScanView {
    pub id: String,
    /// `queued` | `running`.
    pub state: ScanRunState,
    /// `library` | `series` | `issue`.
    pub kind: ScanRunKind,
    pub started_at: String,
    /// The scan-all batch this run belongs to, if any.
    pub batch_id: Option<String>,
    /// Scanner phase (`planning`, `scanning`, `reconciling`,
    /// `enqueueing_thumbnails`, …); `None` until the first progress write.
    pub phase: Option<String>,
    pub completed: Option<u64>,
    pub total: Option<u64>,
    pub current_label: Option<String>,
    pub files_per_sec: Option<f64>,
    /// The row says `queued` / `running` but its queue holds no job at all
    /// (waiting or with a worker), so nothing will advance or close it — a
    /// leftover from a crash or a queue clear. Excluded from `busy`. (A
    /// scan whose queue was cleared mid-run also reads stalled until it
    /// finishes on its own.)
    pub stalled: bool,
}

/// Everything in flight for one library.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct LibraryWorkView {
    pub id: String,
    pub slug: String,
    pub name: String,
    /// The library-wide scan run in flight (running preferred over queued).
    pub scan: Option<ActiveScanView>,
    /// Series- or issue-scoped scan runs in flight for this library
    /// (stalled ones excluded).
    pub scoped_scans: i64,
    /// Active issues.
    pub issues_total: i64,
    /// Issues whose cover thumbnail is current.
    pub covers_ready: i64,
    /// Issues that still have cover work: thumbnail missing or stale, or
    /// (`covers_hash_only`) only the perceptual hash to compute.
    pub covers_remaining: i64,
    pub covers_hash_only: i64,
    /// Issues whose last thumbnail attempt failed.
    pub covers_errored: i64,
    pub cover_jobs_queued: u64,
    pub cover_jobs_running: u64,
    pub page_jobs_queued: u64,
    pub page_jobs_running: u64,
    /// Issues whose content hash is still to compute.
    pub hash_pending: i64,
    /// `true` when a live scan or a thumbnail job is in flight for this
    /// library. Unqueued backlog (`covers_remaining`, `hash_pending`) and
    /// stalled runs do not count.
    pub busy: bool,
}

/// One queue's jobs by where they are held.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct QueueWorkView {
    pub queue: String,
    pub waiting: i64,
    pub scheduled: i64,
    pub in_flight: i64,
    pub dead: i64,
}

/// A metadata batch with member runs still to finish.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct MetadataBatchWorkView {
    pub id: String,
    pub library_id: Option<String>,
    /// `series_issues` | `saved_view` | `library_refresh`.
    pub scope: String,
    /// `running` | `awaiting_quota`.
    pub status: String,
    pub items_total: i64,
    /// Member runs that reached a terminal state.
    pub items_finished: i64,
    pub created_at: String,
    /// `running` with member runs outstanding, but the metadata queues hold
    /// no job — nothing will advance it. Excluded from `busy`.
    pub stalled: bool,
}

/// A long-running task spawned outside the job queues.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct TaskWorkView {
    /// `deep_validate` | `cbl_rematch`.
    pub kind: String,
    pub library_id: Option<String>,
    pub started_at: String,
    /// The `scan_runs` row the task owns (`deep_validate` only).
    pub scan_run_id: Option<String>,
    /// A `deep_validate` run row still `running` with no task in this
    /// process behind it, so nothing will advance or close it (cancel it
    /// through `scan_run_id`). Excluded from `busy`.
    pub stalled: bool,
}

/// A library-wide sidecar re-emit run ([`crate::jobs::sidecar_reemit`]).
/// A stalled run (`run.stalled`) is excluded from `busy`.
#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct SidecarReemitWorkView {
    pub library_name: String,
    pub run: super::sidecar_reemit::SidecarReemitRunView,
}

#[derive(Debug, Serialize, utoipa::ToSchema)]
pub struct BackgroundWorkView {
    pub generated_at: String,
    pub totals: BackgroundWorkTotals,
    /// Every library, in name order (idle ones included, so the page can
    /// show the whole estate).
    pub libraries: Vec<LibraryWorkView>,
    /// Every queue, in a stable order.
    pub queues: Vec<QueueWorkView>,
    pub metadata_batches: Vec<MetadataBatchWorkView>,
    /// Spawned tasks with no queue (process-local): deep validation,
    /// reading-list rematch; plus stalled deep-validation rows.
    pub tasks: Vec<TaskWorkView>,
    /// Sidecar re-emit runs that are live or finished in the last 24 h,
    /// newest first.
    pub sidecar_reemits: Vec<SidecarReemitWorkView>,
}

#[utoipa::path(
    operation_id = "admin_background_work",
    get,
    path = "/admin/background-work",
    responses(
        (status = 200, body = BackgroundWorkView),
        (status = 403, description = "admin only"),
    )
)]
#[handler]
pub async fn background_work(
    State(app): State<AppState>,
    _admin: RequireAdmin,
) -> impl IntoResponse {
    match snapshot(&app).await {
        Ok(view) => Json(view).into_response(),
        Err(e) => {
            tracing::error!(error = %e, "background_work: snapshot failed");
            error(StatusCode::INTERNAL_SERVER_ERROR, "internal", "internal")
        }
    }
}

#[derive(Debug, FromQueryResult)]
struct IssueCounts {
    library_id: Uuid,
    total: i64,
    ready: i64,
    hash_only: i64,
    errored: i64,
    hash_pending: i64,
}

/// Per-library issue roll-up in one pass, over active issues. The cover
/// predicates mirror `post_scan::needs_cover_work_filter`; `hash_pending`
/// is `hash_backfill::progress`'s pending count narrowed to active issues.
///
/// The hashed-cover test is a LEFT JOIN against the set of hashed issues,
/// not a correlated `NOT EXISTS` inside the `FILTER`: the planner prices
/// that SubPlan per row (~1.7e8 on a 50k-issue estate), which trips JIT
/// compilation on every poll — ~300 ms of a ~460 ms query in production,
/// against ~115 ms for the join.
async fn issue_counts<C: ConnectionTrait>(db: &C) -> Result<Vec<IssueCounts>, DbErr> {
    let stmt = Statement::from_sql_and_values(
        db.get_database_backend(),
        r#"
        SELECT
            i.library_id,
            COUNT(*)::BIGINT AS total,
            COUNT(*) FILTER (
                WHERE i.thumbnails_generated_at IS NOT NULL
                  AND i.thumbnail_version >= $1
            )::BIGINT AS ready,
            COUNT(*) FILTER (
                WHERE i.thumbnails_generated_at IS NOT NULL
                  AND i.thumbnail_version >= $1
                  AND h.issue_id IS NULL
            )::BIGINT AS hash_only,
            COUNT(*) FILTER (WHERE i.thumbnails_error IS NOT NULL)::BIGINT AS errored,
            COUNT(*) FILTER (
                WHERE i.hash_algorithm = $2 AND i.removed_at IS NULL
            )::BIGINT AS hash_pending
        FROM issues i
        LEFT JOIN (
            SELECT DISTINCT ic.issue_id
              FROM issue_cover ic
             WHERE ic.kind = 'primary'
               AND ic.ordinal = 0
               AND ic.source_provider = 'archive_extracted'
               AND ic.phash IS NOT NULL
        ) h ON h.issue_id = i.id
        WHERE i.state = 'active'
        GROUP BY i.library_id
        "#,
        [THUMBNAIL_VERSION.into(), HASH_ALGORITHM_PENDING.into()],
    );
    IssueCounts::find_by_statement(stmt).all(db).await
}

#[derive(Debug, FromQueryResult)]
struct BatchRow {
    id: Uuid,
    library_id: Option<Uuid>,
    scope: String,
    status: String,
    items_total: i32,
    items_finished: i64,
    created_at: chrono::DateTime<chrono::FixedOffset>,
}

async fn unfinished_metadata_batches<C: ConnectionTrait>(db: &C) -> Result<Vec<BatchRow>, DbErr> {
    let stmt = Statement::from_string(
        db.get_database_backend(),
        r#"
        SELECT * FROM (
            SELECT b.id, b.library_id, b.scope, b.status, b.items_total, b.created_at,
                   (SELECT COUNT(*) FROM metadata_run r
                     WHERE r.batch_id = b.id
                       AND r.status IN ('completed', 'failed', 'cancelled'))::BIGINT
                       AS items_finished
              FROM metadata_batch b
             WHERE b.status IN ('running', 'awaiting_quota')
        ) t
        -- `metadata_batch.status` is only re-derived when someone reads the
        -- batch, so a batch nobody reopened stays 'running' forever. Trust
        -- the member runs instead.
         WHERE t.items_finished < t.items_total
         ORDER BY t.created_at DESC
         LIMIT 50
        "#,
    );
    BatchRow::find_by_statement(stmt).all(db).await
}

fn active_scan_view(run: &scan_run::Model, stalled: bool) -> ActiveScanView {
    let progress = run.stats.get("progress");
    let str_of = |k: &str| {
        progress
            .and_then(|p| p.get(k))
            .and_then(|v| v.as_str())
            .map(str::to_owned)
    };
    let u64_of = |k: &str| progress.and_then(|p| p.get(k)).and_then(|v| v.as_u64());
    ActiveScanView {
        id: run.id.to_string(),
        state: run.state,
        kind: run.kind,
        started_at: run.started_at.to_rfc3339(),
        batch_id: run.batch_id.map(|b| b.to_string()),
        phase: str_of("phase"),
        completed: u64_of("completed"),
        total: u64_of("total"),
        current_label: str_of("current_label"),
        files_per_sec: progress
            .and_then(|p| p.get("files_per_sec"))
            .and_then(|v| v.as_f64()),
        stalled,
    }
}

async fn snapshot(app: &AppState) -> anyhow::Result<BackgroundWorkView> {
    let libraries = library::Entity::find()
        .order_by_asc(library::Column::Name)
        .all(&app.db)
        .await?;
    // Deep-validate rows are not scans: no queue carries them, so the scan
    // stall rule would always call them stalled. They list under `tasks`.
    let (deep_validate_runs, runs): (Vec<scan_run::Model>, Vec<scan_run::Model>) =
        scan_run::Entity::find()
            .filter(scan_run::Column::State.is_in([ScanRunState::Queued, ScanRunState::Running]))
            .order_by_asc(scan_run::Column::StartedAt)
            .all(&app.db)
            .await?
            .into_iter()
            .partition(|r| r.kind == ScanRunKind::DeepValidate);
    let issues: HashMap<Uuid, IssueCounts> = issue_counts(&app.db)
        .await?
        .into_iter()
        .map(|c| (c.library_id, c))
        .collect();
    let thumb_jobs = thumbnail_job_counts_by_library(app).await;
    let queue_counts = app.jobs.queue_counts().await?;
    let dead: HashMap<&'static str, i64> =
        app.jobs.dead_letter_counts().await?.into_iter().collect();
    let batches = unfinished_metadata_batches(&app.db).await?;

    // A run row is only live while its queue still holds a job for it:
    // library scans ride `scan`, series/issue scans ride `scan_series`.
    let outstanding = |queue: &str| {
        queue_counts
            .iter()
            .find(|c| c.queue == queue)
            .map_or(0, crate::jobs::QueueCount::outstanding)
    };
    let library_scans_live = outstanding("scan") > 0;
    let scoped_scans_live = outstanding("scan_series") > 0;
    let is_stalled = |run: &scan_run::Model| {
        if run.kind == ScanRunKind::Library {
            !library_scans_live
        } else {
            !scoped_scans_live
        }
    };
    let metadata_jobs_live = [
        "metadata_search_series",
        "metadata_search_issue",
        "metadata_apply_series",
        "metadata_apply_issue",
    ]
    .into_iter()
    .any(|q| outstanding(q) > 0);

    let mut totals = BackgroundWorkTotals::default();
    for run in &runs {
        if is_stalled(run) {
            totals.scans_stalled += 1;
        } else if run.state == ScanRunState::Running {
            totals.scans_running += 1;
        } else {
            totals.scans_queued += 1;
        }
    }

    let day_ago = chrono::Utc::now() - chrono::Duration::hours(24);
    let library_names: HashMap<Uuid, String> =
        libraries.iter().map(|l| (l.id, l.name.clone())).collect();
    let sidecar_reemits: Vec<SidecarReemitWorkView> =
        crate::jobs::sidecar_reemit::recent_runs(app, 20)
            .await?
            .into_iter()
            .filter(|r| {
                r.is_live()
                    || r.finished_at
                        .as_deref()
                        .and_then(|t| chrono::DateTime::parse_from_rfc3339(t).ok())
                        .is_some_and(|t| t >= day_ago)
            })
            .map(|r| SidecarReemitWorkView {
                library_name: library_names
                    .get(&r.library_id)
                    .cloned()
                    .unwrap_or_default(),
                run: r.into(),
            })
            .collect();

    let libraries: Vec<LibraryWorkView> = libraries
        .into_iter()
        .map(|lib| {
            let lib_runs = || runs.iter().filter(|r| r.library_id == lib.id);
            // Running beats queued; within a state the oldest run wins.
            let scan = lib_runs()
                .filter(|r| r.kind == ScanRunKind::Library)
                .min_by_key(|r| r.state != ScanRunState::Running)
                .map(|r| active_scan_view(r, is_stalled(r)));
            let scoped_scans = lib_runs()
                .filter(|r| r.kind != ScanRunKind::Library && !is_stalled(r))
                .count() as i64;
            let c = issues.get(&lib.id);
            let ready = c.map_or(0, |c| c.ready);
            let total = c.map_or(0, |c| c.total);
            let hash_only = c.map_or(0, |c| c.hash_only);
            let covers_remaining = (total - ready).max(0) + hash_only;
            let hash_pending = c.map_or(0, |c| c.hash_pending);
            let jobs = thumb_jobs
                .get(&lib.id)
                .copied()
                .unwrap_or(ThumbJobCounts::default());
            totals.covers_remaining += covers_remaining;
            totals.hash_pending += hash_pending;
            let thumbs_active = jobs.jobs > 0;
            LibraryWorkView {
                id: lib.id.to_string(),
                slug: lib.slug,
                name: lib.name,
                busy: scan.as_ref().is_some_and(|s| !s.stalled)
                    || scoped_scans > 0
                    || thumbs_active,
                scan,
                scoped_scans,
                issues_total: total,
                covers_ready: ready,
                covers_remaining,
                covers_hash_only: hash_only,
                covers_errored: c.map_or(0, |c| c.errored),
                cover_jobs_queued: jobs.cover_queued,
                cover_jobs_running: jobs.cover_running,
                page_jobs_queued: jobs.page_map_queued,
                page_jobs_running: jobs.page_map_running,
                hash_pending,
            }
        })
        .collect();

    let queues: Vec<QueueWorkView> = queue_counts
        .iter()
        .map(|c| {
            totals.jobs_outstanding += c.outstanding();
            if c.queue == "post_scan_thumbs" {
                totals.thumbs_outstanding = c.outstanding();
            }
            totals.jobs_in_flight += c.in_flight;
            let dead = dead.get(c.queue).copied().unwrap_or(0);
            totals.jobs_dead += dead;
            QueueWorkView {
                queue: c.queue.to_owned(),
                waiting: c.waiting,
                scheduled: c.scheduled,
                in_flight: c.in_flight,
                dead,
            }
        })
        .collect();

    let metadata_batches: Vec<MetadataBatchWorkView> = batches
        .into_iter()
        .map(|b| MetadataBatchWorkView {
            stalled: b.status == "running" && !metadata_jobs_live,
            id: b.id.to_string(),
            library_id: b.library_id.map(|l| l.to_string()),
            scope: b.scope,
            status: b.status,
            items_total: i64::from(b.items_total),
            items_finished: b.items_finished,
            created_at: b.created_at.to_rfc3339(),
        })
        .collect();

    if totals.thumbs_outstanding > 0 {
        totals.thumbs_per_min = app.thumbs_per_min();
        totals.thumbs_eta_secs = totals
            .thumbs_per_min
            .filter(|rate| *rate > 0.0)
            .map(|rate| (totals.thumbs_outstanding as f64 / rate * 60.0).ceil() as u64);
    }

    let live_tasks = app.running_background_tasks();
    let mut tasks: Vec<TaskWorkView> = live_tasks
        .iter()
        .map(|t| TaskWorkView {
            kind: t.kind.to_owned(),
            library_id: t.library_id.map(|l| l.to_string()),
            started_at: t.started_at.to_rfc3339(),
            scan_run_id: t.run_id.map(|r| r.to_string()),
            stalled: false,
        })
        .collect();
    // A deep-validate row is live while a task in this process owns it.
    tasks.extend(
        deep_validate_runs
            .iter()
            .filter(|r| !live_tasks.iter().any(|t| t.run_id == Some(r.id)))
            .map(|r| TaskWorkView {
                kind: crate::library::deep_validate::TASK_KIND.to_owned(),
                library_id: Some(r.library_id.to_string()),
                started_at: r.started_at.to_rfc3339(),
                scan_run_id: Some(r.id.to_string()),
                stalled: true,
            }),
    );

    totals.busy = totals.scans_running + totals.scans_queued + totals.jobs_outstanding > 0
        || metadata_batches
            .iter()
            .any(|b| b.status == "running" && !b.stalled)
        || tasks.iter().any(|t| !t.stalled)
        || sidecar_reemits
            .iter()
            .any(|r| !r.run.stalled && matches!(r.run.status.as_str(), "running" | "draining"));

    Ok(BackgroundWorkView {
        generated_at: chrono::Utc::now().to_rfc3339(),
        totals,
        libraries,
        queues,
        metadata_batches,
        tasks,
        sidecar_reemits,
    })
}
