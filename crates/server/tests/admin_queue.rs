//! Integration tests for `/admin/queue/*` — covers the audit-log
//! discipline gap closed in M1 of the incompleteness-cleanup plan
//! (audit finding B-1).

mod common;

use apalis::prelude::TaskSink;
use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use common::TestApp;
use redis::AsyncCommands;
use sea_orm::EntityTrait;
use serde_json::{Value, json};
use server::jobs::scan;
use tower::ServiceExt;
use uuid::Uuid;

struct Authed {
    session: String,
    csrf: String,
}

impl Authed {
    fn cookie(&self) -> String {
        format!(
            "__Host-comic_session={}; __Host-comic_csrf={}",
            self.session, self.csrf
        )
    }
}

async fn register_authed(app: &TestApp, email: &str, password: &str) -> Authed {
    let resp = app
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/local/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(format!(
                    r#"{{"email":"{email}","password":"{password}"}}"#
                )))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED, "registration failed");
    let cookies: Vec<String> = resp
        .headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .map(str::to_owned)
        .collect();
    let extract = |prefix: &str| -> String {
        cookies
            .iter()
            .find(|c| c.starts_with(prefix))
            .map(|c| {
                c.split(';')
                    .next()
                    .unwrap()
                    .trim_start_matches(prefix)
                    .to_owned()
            })
            .expect(prefix)
    };
    Authed {
        session: extract("__Host-comic_session="),
        csrf: extract("__Host-comic_csrf="),
    }
}

async fn body_json(resp: axum::http::Response<Body>) -> Value {
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    if bytes.is_empty() {
        return Value::Null;
    }
    serde_json::from_slice(&bytes).unwrap()
}

async fn send_authed(
    app: &TestApp,
    auth: &Authed,
    method: Method,
    path: &str,
    body: Option<Value>,
) -> axum::http::Response<Body> {
    let mut b = Request::builder()
        .method(method)
        .uri(path)
        .header(header::COOKIE, auth.cookie())
        .header("x-csrf-token", &auth.csrf);
    let body_inner = if let Some(json) = body {
        b = b.header(header::CONTENT_TYPE, "application/json");
        Body::from(serde_json::to_vec(&json).unwrap())
    } else {
        Body::empty()
    };
    app.router
        .clone()
        .oneshot(b.body(body_inner).unwrap())
        .await
        .unwrap()
}

// ───── Audit log (B-1) ─────

#[tokio::test]
async fn clear_queue_writes_audit_row() {
    // The B-1 audit-finding fix: every mutating admin handler emits via
    // `crate::audit::record` per CLAUDE.md. `clear_queue` was the
    // singular gap; this asserts the row lands with the expected shape.
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;

    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/clear",
        Some(json!({ "target": "all" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    use entity::audit_log;
    let rows = audit_log::Entity::find()
        .all(&app.state().db)
        .await
        .expect("audit_log query");
    let row = rows
        .iter()
        .find(|r| r.action == "admin.queue.clear")
        .expect("no admin.queue.clear audit row written");

    // Forensic invariants on the audit row.
    assert_eq!(row.target_type.as_deref(), Some("queue"));
    assert!(
        row.target_id.is_none(),
        "queue is not a single addressable entity; target_id must be None"
    );
    assert_eq!(row.actor_type, "user");

    // Payload shape: target tag + before/after depth snapshots so the
    // row is self-documenting without cross-referencing.
    let payload = &row.payload;
    assert_eq!(payload["target"], "all");
    assert!(
        payload.get("deleted_keys").is_some(),
        "payload missing deleted_keys"
    );
    assert!(
        payload["before"].is_object(),
        "payload.before should be the queue-depth snapshot"
    );
    assert!(payload["after"].is_object(), "payload.after missing");
    assert!(
        payload["before"].get("total").is_some(),
        "before.total absent — depth shape changed unexpectedly"
    );
}

#[tokio::test]
async fn clear_queue_audit_uses_target_tag_from_request() {
    // Confirm the audit row's `payload.target` mirrors the request — so
    // an operator scanning audit history can tell at a glance whether
    // someone cleared everything or just the thumbnail queue.
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;

    for target in ["scans", "thumbnails"] {
        let resp = send_authed(
            &app,
            &admin,
            Method::POST,
            "/api/admin/queue/clear",
            Some(json!({ "target": target })),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK, "{target} clear failed");
    }

    use entity::audit_log;
    let rows = audit_log::Entity::find()
        .all(&app.state().db)
        .await
        .expect("audit_log query");
    let actions: Vec<_> = rows
        .iter()
        .filter(|r| r.action == "admin.queue.clear")
        .map(|r| r.payload["target"].as_str().unwrap_or("").to_owned())
        .collect();
    assert!(
        actions.iter().any(|t| t == "scans"),
        "no audit row tagged target=scans (got {actions:?})"
    );
    assert!(
        actions.iter().any(|t| t == "thumbnails"),
        "no audit row tagged target=thumbnails (got {actions:?})"
    );
}

#[tokio::test]
async fn clear_queue_requires_admin() {
    // Non-admin caller must hit the RequireAdmin gate (403) AND must
    // not write an audit row — the action never happened.
    let app = TestApp::spawn().await;
    let _admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let user = register_authed(&app, "user@example.com", "correctly-horse-battery").await;

    let resp = send_authed(
        &app,
        &user,
        Method::POST,
        "/api/admin/queue/clear",
        Some(json!({ "target": "all" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);

    use entity::audit_log;
    let rows = audit_log::Entity::find()
        .all(&app.state().db)
        .await
        .expect("audit_log query");
    assert!(
        !rows.iter().any(|r| r.action == "admin.queue.clear"),
        "non-admin got blocked but an audit row was written anyway"
    );
}

// ───── Dead-job inspection / retry / purge (D8b) ─────

/// `(dead_set, data_hash, meta_hash_prefix, conn)` for the `scan` queue,
/// resolved from the app's own apalis storage config so the keys match
/// production. A job's meta hash is `{meta_hash_prefix}:{task_id}`.
fn scan_dead_keys(app: &TestApp) -> (String, String, String, redis::aio::ConnectionManager) {
    let st = app.state();
    let storage = st.jobs.scan_storage.clone();
    let data = storage.get_config().job_data_hash();
    let meta = storage.get_config().job_meta_hash();
    let dead = storage.get_config().dead_jobs_set();
    (dead, data, meta, st.jobs.redis.clone())
}

/// Seed one dead-lettered job the way apalis-redis 1.0 leaves it: id in the
/// dead SET, bare args JSON in the data hash, kill time + last error in the
/// job's meta hash.
async fn seed_dead_job(
    conn: &mut redis::aio::ConnectionManager,
    (dead, data, meta): (&str, &str, &str),
    id: &str,
    done_at: i64,
    args: serde_json::Value,
    error: &str,
) {
    let _: i64 = conn.sadd(dead, id).await.unwrap();
    let _: i64 = conn.hset(data, id, args.to_string()).await.unwrap();
    let _: () = conn
        .hset_multiple(
            format!("{meta}:{id}"),
            &[
                ("status", "Failed".to_owned()),
                ("done_at", done_at.to_string()),
                ("result", error.to_owned()),
            ],
        )
        .await
        .unwrap();
}

#[tokio::test]
async fn dead_jobs_lists_seeded_failures_newest_first() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let (dead, data, meta, mut conn) = scan_dead_keys(&app);

    // Seed two dead jobs: older (killed at 1000) + newer (killed at 2000).
    // The list reads the stored args JSON and the meta hash, so seed both.
    for (id, done_at, lib) in [
        ("task-old", 1000i64, "lib-a"),
        ("task-new", 2000i64, "lib-b"),
    ] {
        seed_dead_job(
            &mut conn,
            (&dead, &data, &meta),
            id,
            done_at,
            json!({ "library_id": lib, "force": false }),
            &format!("boom {id}"),
        )
        .await;
    }

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/dead-jobs?queue=scan",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;

    assert_eq!(body["queue"], "scan");
    assert_eq!(body["total"], 2);
    let jobs = body["jobs"].as_array().expect("jobs array");
    assert_eq!(jobs.len(), 2);
    // Newest-killed first.
    assert_eq!(jobs[0]["task_id"], "task-new");
    assert_eq!(jobs[0]["failed_at"], 2000);
    assert_eq!(jobs[0]["error"], "boom task-new");
    assert_eq!(
        jobs[0]["payload"]["library_id"], "lib-b",
        "payload should be the job's args sub-object"
    );
    assert_eq!(jobs[1]["task_id"], "task-old");
}

#[tokio::test]
async fn dead_jobs_unknown_queue_returns_422() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/dead-jobs?queue=bogus",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = body_json(resp).await;
    assert_eq!(body["error"]["code"], "unknown_queue");
}

/// apalis-redis ≥ 1.2 creates a *new* dead key as a ZSET scored by kill time
/// (only a key that already exists keeps its SET type). Every dead-key reader
/// used set-only commands, so once a queue's dead key was created fresh —
/// e.g. after a purge — the Background work snapshot, the dead-letter
/// counts and the Failed jobs tab all failed with `WRONGTYPE` (prod
/// 2026-12-08). All of them must read either type.
#[tokio::test]
async fn dead_key_created_as_zset_is_read_everywhere() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let (dead, data, meta, mut conn) = scan_dead_keys(&app);

    for (id, done_at) in [("z-old", 1000i64), ("z-new", 2000i64)] {
        let _: i64 = conn.zadd(&dead, id, done_at).await.unwrap();
        let _: i64 = conn.hset(&data, id, json!({}).to_string()).await.unwrap();
        let _: () = conn
            .hset_multiple(
                format!("{meta}:{id}"),
                &[
                    ("status", "Failed".to_owned()),
                    ("done_at", done_at.to_string()),
                    ("result", format!("boom {id}")),
                ],
            )
            .await
            .unwrap();
    }
    let key_type: String = redis::cmd("TYPE")
        .arg(&dead)
        .query_async(&mut conn)
        .await
        .unwrap();
    assert_eq!(key_type, "zset", "precondition: the 1.2+ layout");

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/background-work",
        None,
    )
    .await;
    assert_eq!(
        resp.status(),
        StatusCode::OK,
        "snapshot survives a ZSET dead key"
    );
    let body = body_json(resp).await;
    assert_eq!(body["totals"]["jobs_dead"], 2);

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/dead-letters",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    let scan = body["queues"]
        .as_array()
        .expect("queues array")
        .iter()
        .find(|q| q["queue"] == "scan")
        .expect("scan queue listed");
    assert_eq!(scan["count"], 2);

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/dead-jobs?queue=scan",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert_eq!(body["total"], 2);
    assert_eq!(body["jobs"][0]["task_id"], "z-new");
    assert_eq!(body["jobs"][1]["task_id"], "z-old");

    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/dead-jobs/purge",
        Some(json!({ "queue": "scan" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert_eq!(body["purged"], 2);
    let left: bool = conn.exists(&dead).await.unwrap();
    assert!(!left, "purge removes the ZSET dead key");
}

#[tokio::test]
async fn retry_dead_job_reenqueues_and_audits() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let st = app.state();
    let mut storage = st.jobs.scan_storage.clone();

    // Enqueue a real job so a *valid* encoded payload lands in the data
    // hash (what the typed retry deserializes), then simulate apalis's kill:
    // pull it off the pending list and drop it into the dead set.
    storage
        .push(scan::Job {
            library_id: Uuid::now_v7(),
            scan_run_id: Uuid::now_v7(),
            force: false,
            scope: None,
        })
        .await
        .expect("push");

    // apalis-redis 1.0 parks a fresh push in `scheduled` (run_at = now)
    // until a worker's fetch promotes it to `active`; no worker runs here.
    let active = storage.get_config().active_jobs_list();
    let scheduled = storage.get_config().scheduled_jobs_set();
    let (dead, _data, meta, mut conn) = scan_dead_keys(&app);
    let mut pending: Vec<String> = conn.lrange(&active, 0, -1).await.unwrap();
    let parked: Vec<String> = conn.zrange(&scheduled, 0, -1).await.unwrap();
    pending.extend(parked);
    let task_id = pending.last().cloned().expect("pushed job is pending");
    let _: i64 = conn.lrem(&active, 0, &task_id).await.unwrap();
    let _: i64 = conn.zrem(&scheduled, &task_id).await.unwrap();
    let _: i64 = conn.sadd(&dead, &task_id).await.unwrap();
    let _: () = conn
        .hset_multiple(
            format!("{meta}:{task_id}"),
            &[
                ("status", "Failed"),
                ("done_at", "1000"),
                ("result", "boom"),
            ],
        )
        .await
        .unwrap();

    // Precondition: nothing pending, exactly one dead.
    assert_eq!(
        st.jobs.waiting_len(&storage).await.unwrap(),
        0,
        "pending drained for the sim"
    );
    let dead_n: i64 = conn.scard(&dead).await.unwrap();
    assert_eq!(dead_n, 1);

    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/dead-jobs/retry",
        Some(json!({ "queue": "scan", "task_id": task_id })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert_eq!(body["retried"], true);

    // Old dead entry gone; a fresh copy re-enqueued onto pending.
    let dead_after: i64 = conn.scard(&dead).await.unwrap();
    assert_eq!(dead_after, 0, "old dead entry removed on retry");
    assert_eq!(
        st.jobs.waiting_len(&storage).await.unwrap(),
        1,
        "a fresh job was re-enqueued onto the pending list"
    );

    use entity::audit_log;
    let rows = audit_log::Entity::find().all(&st.db).await.unwrap();
    assert!(
        rows.iter().any(|r| r.action == "admin.queue.job.retry"
            && r.target_id.as_deref() == Some(task_id.as_str())),
        "expected an admin.queue.job.retry audit row for {task_id}"
    );
}

#[tokio::test]
async fn retry_unknown_dead_job_returns_404() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;

    // Well-formed ULID that isn't in the dead set.
    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/dead-jobs/retry",
        Some(json!({ "queue": "scan", "task_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn purge_dead_jobs_clears_set_and_audits() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let (dead, data, meta, mut conn) = scan_dead_keys(&app);

    for id in ["d1", "d2", "d3"] {
        seed_dead_job(
            &mut conn,
            (&dead, &data, &meta),
            id,
            1000,
            json!({}),
            "boom",
        )
        .await;
    }

    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/dead-jobs/purge",
        Some(json!({ "queue": "scan" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert_eq!(body["purged"], 3);

    let remaining: i64 = conn.scard(&dead).await.unwrap();
    assert_eq!(remaining, 0, "dead set emptied");
    let meta_left: bool = conn.exists(format!("{meta}:d1")).await.unwrap();
    assert!(!meta_left, "meta hashes purged with the set");

    use entity::audit_log;
    let rows = audit_log::Entity::find()
        .all(&app.state().db)
        .await
        .unwrap();
    assert!(
        rows.iter()
            .any(|r| r.action == "admin.queue.dead.purge" && r.payload["purged"] == 3),
        "expected an admin.queue.dead.purge audit row"
    );
}

#[tokio::test]
async fn dead_job_endpoints_require_admin() {
    let app = TestApp::spawn().await;
    let _admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let user = register_authed(&app, "user@example.com", "correctly-horse-battery").await;

    let list = send_authed(
        &app,
        &user,
        Method::GET,
        "/api/admin/queue/dead-jobs?queue=scan",
        None,
    )
    .await;
    assert_eq!(list.status(), StatusCode::FORBIDDEN);

    let retry = send_authed(
        &app,
        &user,
        Method::POST,
        "/api/admin/queue/dead-jobs/retry",
        Some(json!({ "queue": "scan", "task_id": "01ARZ3NDEKTSV4RRFFQ69G5FAV" })),
    )
    .await;
    assert_eq!(retry.status(), StatusCode::FORBIDDEN);

    let purge = send_authed(
        &app,
        &user,
        Method::POST,
        "/api/admin/queue/dead-jobs/purge",
        Some(json!({ "queue": "scan" })),
    )
    .await;
    assert_eq!(purge.status(), StatusCode::FORBIDDEN);
}

// ───── Queue depth counts every unfinished job ─────

#[tokio::test]
async fn queue_depth_counts_jobs_held_by_a_worker_and_retry_delayed() {
    // apalis's own `len()` is only the `active` list, so a queue whose last
    // jobs were all executing read 0 and the header pill vanished mid-drain.
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let st = app.state();
    let cfg = st.jobs.post_scan_thumbs_storage.get_config().clone();
    let mut conn = st.jobs.redis.clone();

    // Two waiting, one retry-delayed, three fetched by a worker.
    let _: i64 = conn
        .rpush(cfg.active_jobs_list(), &["w1", "w2"])
        .await
        .unwrap();
    let _: i64 = conn
        .zadd(cfg.scheduled_jobs_set(), "s1", 9_999_999_999i64)
        .await
        .unwrap();
    // apalis-redis 1.0 registers workers by name in `{queue}:workers`; each
    // worker's fetched jobs sit in `{queue}:inflight:{worker}`.
    let inflight = format!("{}:worker-a", cfg.inflight_jobs_set());
    let _: i64 = conn
        .zadd(cfg.workers_set(), "worker-a", 1i64)
        .await
        .unwrap();
    let _: i64 = conn.sadd(&inflight, &["r1", "r2", "r3"]).await.unwrap();

    let resp = send_authed(&app, &admin, Method::GET, "/api/admin/queue-depth", None).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;

    assert_eq!(body["post_scan_thumbs"], 6);
    assert_eq!(body["total"], 6);
    assert_eq!(body["in_flight"], 3);
    let queues = body["queues"].as_array().expect("queues array");
    assert_eq!(
        queues.len(),
        server::jobs::QUEUE_COUNT,
        "one entry per queue"
    );
    let thumbs = queues
        .iter()
        .find(|q| q["queue"] == "post_scan_thumbs")
        .expect("thumbs entry");
    assert_eq!(thumbs["waiting"], 2);
    assert_eq!(thumbs["scheduled"], 1);
    assert_eq!(thumbs["in_flight"], 3);
}

#[tokio::test]
async fn outstanding_thumb_jobs_decodes_what_apalis_stored() {
    // The boot re-seed of the thumbnail job marks reads real apalis
    // payloads; push through the storage so an encoding change fails here.
    use server::jobs::post_scan::{ThumbsJob, ThumbsJobKind};
    let app = TestApp::spawn().await;
    let st = app.state();
    let mut storage = st.jobs.post_scan_thumbs_storage.clone();
    storage.push(ThumbsJob::cover("issue-a")).await.unwrap();
    storage.push(ThumbsJob::strip("issue-b")).await.unwrap();

    let mut jobs = st.jobs.outstanding_thumb_jobs().await.unwrap();
    jobs.sort_by(|a, b| a.issue_id.cmp(&b.issue_id));
    assert_eq!(jobs.len(), 2);
    assert_eq!(jobs[0].issue_id, "issue-a");
    assert_eq!(jobs[0].kind, ThumbsJobKind::Cover);
    assert_eq!(jobs[1].issue_id, "issue-b");
    assert_eq!(jobs[1].kind, ThumbsJobKind::Strip);
}

// ───── Clearing the scan queue closes the runs it orphans ─────

#[tokio::test]
async fn clear_scans_cancels_queued_runs_and_finalizes_their_batch() {
    // The jobs that would have started `queued` runs are deleted by the
    // clear; without closing the rows they — and their scan-all batch —
    // read as in progress forever.
    use chrono::Utc;
    use sea_orm::{ActiveModelTrait, Set};
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let st = app.state();
    let dir = tempfile::tempdir().unwrap();
    let lib_id = common::seed::LibrarySeed::new(dir.path())
        .insert(&st.db)
        .await;
    let now = Utc::now().fixed_offset();
    let batch_id = Uuid::now_v7();
    entity::scan_batch::ActiveModel {
        id: Set(batch_id),
        kind: Set(entity::scan_batch::ScanBatchKind::ScanAll),
        actor_id: Set(None),
        force: Set(false),
        started_at: Set(now),
        ended_at: Set(None),
        library_count: Set(1),
        state: Set(entity::scan_batch::ScanBatchState::Running),
    }
    .insert(&st.db)
    .await
    .unwrap();
    let run_id = Uuid::now_v7();
    entity::scan_run::ActiveModel {
        id: Set(run_id),
        library_id: Set(lib_id),
        state: Set(entity::scan_run::ScanRunState::Queued),
        started_at: Set(now),
        ended_at: Set(None),
        stats: Set(json!({})),
        error: Set(None),
        kind: Set(entity::scan_run::ScanRunKind::Library),
        series_id: Set(None),
        issue_id: Set(None),
        batch_id: Set(Some(batch_id)),
    }
    .insert(&st.db)
    .await
    .unwrap();

    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/clear",
        Some(json!({ "target": "scans" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert_eq!(body["cancelled_scan_runs"], 1);

    let run = entity::scan_run::Entity::find_by_id(run_id)
        .one(&st.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.state, entity::scan_run::ScanRunState::Cancelled);
    assert!(run.ended_at.is_some());
    let batch = entity::scan_batch::Entity::find_by_id(batch_id)
        .one(&st.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        batch.state,
        entity::scan_batch::ScanBatchState::Failed,
        "no member completed"
    );
    assert!(batch.ended_at.is_some());
}

#[tokio::test]
async fn scan_that_fails_before_opening_closes_its_queued_run() {
    // Runs are pre-inserted `queued` at enqueue time. A scan that fails
    // validation never opens (or finalizes) the row, so the job handler
    // must close it — otherwise it reads as queued forever.
    use chrono::Utc;
    use sea_orm::{ActiveModelTrait, Set};
    let app = TestApp::spawn().await;
    let st = app.state();
    let missing_root = std::path::Path::new("/nonexistent/folio-test-library-root");
    let lib_id = common::seed::LibrarySeed::new(missing_root)
        .insert(&st.db)
        .await;
    let run_id = Uuid::now_v7();
    entity::scan_run::ActiveModel {
        id: Set(run_id),
        library_id: Set(lib_id),
        state: Set(entity::scan_run::ScanRunState::Queued),
        started_at: Set(Utc::now().fixed_offset()),
        ended_at: Set(None),
        stats: Set(json!({})),
        error: Set(None),
        kind: Set(entity::scan_run::ScanRunKind::Library),
        series_id: Set(None),
        issue_id: Set(None),
        batch_id: Set(None),
    }
    .insert(&st.db)
    .await
    .unwrap();

    scan::handle(
        scan::Job {
            library_id: lib_id,
            scan_run_id: run_id,
            force: false,
            scope: None,
        },
        apalis::prelude::Data::new(st.clone()),
    )
    .await
    .expect("handler swallows scan failures");

    let run = entity::scan_run::Entity::find_by_id(run_id)
        .one(&st.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.state, entity::scan_run::ScanRunState::Failed);
    assert!(run.ended_at.is_some());
    assert!(run.error.is_some());
}

#[tokio::test]
async fn dead_jobs_resolve_their_targets_to_labels_and_slugs() {
    use common::seed::{IssueSeed, SeriesSeed, seed_library};
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let db = app.state().db.clone();
    let tmp = tempfile::tempdir().unwrap();
    let lib_id = seed_library(&db, tmp.path()).await;
    let series_id = SeriesSeed::new(lib_id, "The Flash").insert(&db).await;
    let file = tmp.path().join("flash-012.cbz");
    let issue_id = IssueSeed::new(lib_id, series_id, &file, b"flash-12", 12.0)
        .with_title("Learning Curve")
        .insert(&db)
        .await;
    let series_slug = entity::series::Entity::find_by_id(series_id)
        .one(&db)
        .await
        .unwrap()
        .unwrap()
        .slug;
    let issue_slug = entity::issue::Entity::find_by_id(issue_id.clone())
        .one(&db)
        .await
        .unwrap()
        .unwrap()
        .slug;

    // A dead job whose args name an issue by hash, a series and a library
    // by UUID — the shapes the apply / rewrite / scan queues use.
    let (dead, data, meta, mut conn) = scan_dead_keys(&app);
    seed_dead_job(
        &mut conn,
        (&dead, &data, &meta),
        "task-x",
        3000,
        json!({
            "issue_id": issue_id,
            "series_id": series_id.to_string(),
            "library_id": lib_id.to_string(),
            "actor_id": Uuid::now_v7().to_string(),
        }),
        "boom",
    )
    .await;

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/dead-jobs?queue=scan",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    let targets = body["jobs"][0]["targets"].as_array().expect("targets");
    assert_eq!(targets.len(), 3, "{body}");
    assert_eq!(targets[0]["kind"], "issue");
    assert_eq!(targets[0]["label"], "The Flash #12 — Learning Curve");
    assert_eq!(targets[0]["series_slug"], series_slug);
    assert_eq!(targets[0]["issue_slug"], issue_slug);
    assert_eq!(targets[1]["kind"], "series");
    assert!(
        targets[1]["label"]
            .as_str()
            .unwrap()
            .starts_with("The Flash"),
        "{body}"
    );
    assert_eq!(targets[1]["series_slug"], series_slug);
    assert_eq!(targets[2]["kind"], "library");
    assert!(targets[2]["library_slug"].is_string());
    // The raw payload is still there for the details view.
    assert_eq!(body["jobs"][0]["payload"]["issue_id"], issue_id);
}

// ───── Job lanes (Flair phase 5 B4) ─────

#[tokio::test]
async fn queue_jobs_lists_lanes_with_cards_and_targets() {
    use common::seed::{seed_issue, seed_library, seed_series};
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let st = app.state();
    let tmp = tempfile::tempdir().unwrap();
    let lib = seed_library(&st.db, tmp.path()).await;
    let series = seed_series(&st.db, lib, "Lane Test").await;
    let issue = seed_issue(
        &st.db,
        lib,
        series,
        &tmp.path().join("Lane Test 001.cbz"),
        b"lane-test-bytes",
        1.0,
    )
    .await;

    let cfg = st.jobs.post_scan_thumbs_storage.get_config().clone();
    let mut conn = st.jobs.redis.clone();
    let payload = json!({ "issue_id": issue, "kind": "cover" }).to_string();
    for id in ["w1", "w2", "w3", "s1", "r1", "r2", "done1"] {
        let _: i64 = conn.hset(cfg.job_data_hash(), id, &payload).await.unwrap();
    }
    // Three waiting in the list, one due in `scheduled` (a fresh push), one
    // retry-delayed, two fetched by a worker.
    let _: i64 = conn
        .rpush(cfg.active_jobs_list(), &["w1", "w2", "w3"])
        .await
        .unwrap();
    let _: i64 = conn
        .zadd(cfg.scheduled_jobs_set(), "due1", 1i64)
        .await
        .unwrap();
    let _: i64 = conn
        .zadd(cfg.scheduled_jobs_set(), "s1", 9_999_999_999i64)
        .await
        .unwrap();
    let _: () = conn
        .hset_multiple(format!("{}:s1", cfg.job_meta_hash()), &[("attempts", "2")])
        .await
        .unwrap();
    let _: i64 = conn
        .zadd(cfg.workers_set(), "worker-a", 1i64)
        .await
        .unwrap();
    let _: i64 = conn
        .sadd(
            format!("{}:worker-a", cfg.inflight_jobs_set()),
            &["r1", "r2"],
        )
        .await
        .unwrap();
    // The hub saw r2 start, and one job finish.
    let _r2 = st
        .job_activity
        .start("post_scan_thumbs", "r2".into(), Some(1));
    let done = st
        .job_activity
        .start("post_scan_thumbs", "done1".into(), Some(1));
    st.job_activity
        .finish(done, false, Some("bad archive".into()), Some(1));

    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/jobs?queue=post_scan_thumbs&limit=2",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    let queues = body["queues"].as_array().unwrap();
    assert_eq!(queues.len(), 1);
    let q = &queues[0];
    assert_eq!(q["queue"], "post_scan_thumbs");

    // Waiting: list head first, capped at the limit, exact count incl. due.
    assert_eq!(q["waiting_count"], 4);
    let waiting: Vec<&str> = q["waiting"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["task_id"].as_str().unwrap())
        .collect();
    assert_eq!(waiting, ["w1", "w2"]);
    let w1 = &q["waiting"][0];
    assert_eq!(w1["state"], "waiting");
    assert_eq!(w1["label"], "Cover thumbnail");
    assert_eq!(w1["target"]["kind"], "issue");
    assert_eq!(w1["target"]["id"], issue);
    assert!(
        w1["target"]["title"]
            .as_str()
            .unwrap()
            .starts_with("Lane Test #1")
    );
    assert_eq!(
        w1["target"]["cover_url"],
        format!("/issues/{issue}/pages/0/thumb")
    );
    assert_eq!(w1["target"]["library"]["id"], lib.to_string());

    // Scheduled: the retry-delayed one, with attempt + next_run_at.
    assert_eq!(q["scheduled_count"], 1);
    let s1 = &q["scheduled"][0];
    assert_eq!(s1["task_id"], "s1");
    assert_eq!(s1["attempt"], 2);
    assert!(s1["next_run_at"].as_str().is_some());

    // Running: the executing one (started_at known) before the prefetched.
    assert_eq!(q["running_count"], 2);
    assert_eq!(q["running"][0]["task_id"], "r2");
    assert!(q["running"][0]["started_at"].as_str().is_some());
    assert_eq!(q["running"][1]["task_id"], "r1");
    assert!(q["running"][1]["started_at"].is_null());

    // Recent: from the hub's ring.
    assert_eq!(q["recent_count"], 1);
    let d = &q["recent"][0];
    assert_eq!(d["task_id"], "done1");
    assert_eq!(d["state"], "done");
    assert_eq!(d["ok"], false);
    assert_eq!(d["error"], "bad archive");
    assert!(d["duration_ms"].as_u64().is_some());

    // Omitting `queue` lists every queue.
    let resp = send_authed(&app, &admin, Method::GET, "/api/admin/queue/jobs", None).await;
    assert_eq!(resp.status(), StatusCode::OK);
    let body = body_json(resp).await;
    assert_eq!(
        body["queues"].as_array().unwrap().len(),
        server::jobs::QUEUE_COUNT
    );

    // Lane counts for the activity event agree with the listing.
    let counts = st.jobs.lane_counts(&["post_scan_thumbs"]).await.unwrap();
    assert_eq!(counts[0].1.waiting, 4);
    assert_eq!(counts[0].1.scheduled, 1);
    assert_eq!(counts[0].1.running, 2);
}

#[tokio::test]
async fn queue_jobs_rejects_unknown_queue_and_non_admins() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let resp = send_authed(
        &app,
        &admin,
        Method::GET,
        "/api/admin/queue/jobs?queue=nope",
        None,
    )
    .await;
    assert_eq!(resp.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let user = register_authed(&app, "user@example.com", "correctly-horse-battery").await;
    let resp = send_authed(&app, &user, Method::GET, "/api/admin/queue/jobs", None).await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

/// Clearing drops jobs, never the live workers' registrations: apalis
/// refuses to fetch for a worker missing from `{queue}:workers`, so the
/// old clear killed the queue's worker until the job monitor restarted.
#[tokio::test]
async fn clear_keeps_worker_registrations() {
    let app = TestApp::spawn().await;
    let admin = register_authed(&app, "admin@example.com", "correctly-horse-battery").await;
    let st = app.state();
    let cfg = server::jobs::storage_config::<server::jobs::post_scan::ThumbsJob>();
    let mut conn = st.jobs.redis.clone();
    let workers = cfg.workers_set();
    let meta = format!("{}:metadata:post_scan_thumbs", workers);
    let _: () = conn
        .zadd(&workers, "post_scan_thumbs", 1_i64)
        .await
        .unwrap();
    let _: () = conn.hset(&meta, "service", "x").await.unwrap();
    let _: () = conn
        .rpush(cfg.active_jobs_list(), "queued-task")
        .await
        .unwrap();

    let resp = send_authed(
        &app,
        &admin,
        Method::POST,
        "/api/admin/queue/clear",
        Some(json!({ "target": "thumbnails" })),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);

    let queued: bool = conn.exists(cfg.active_jobs_list()).await.unwrap();
    assert!(!queued, "queued jobs are cleared");
    let still: Option<i64> = conn.zscore(&workers, "post_scan_thumbs").await.unwrap();
    assert_eq!(still, Some(1), "worker registration kept");
    let meta_kept: bool = conn.exists(&meta).await.unwrap();
    assert!(meta_kept, "worker metadata kept");
}
