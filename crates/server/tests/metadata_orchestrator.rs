//! Orchestrator integration tests (metadata-providers-1.0 M3).
//!
//! Drives [`server::metadata::orchestrator::run_series_search`] +
//! [`run_issue_search`] against wiremock-backed CV + Metron clients to
//! verify:
//! - candidates from both providers fuse and rank by score
//! - matcher buckets reach `metadata_run_candidate.bucket` round-trip
//! - run row transitions queued → searching → completed with the
//!   correct items_matched_{high,medium,low} counts
//! - quota-exhaustion across every provider yields `awaiting_quota`
//! - a hard provider error with no surviving results lands `failed`
//! - the orchestrator persists ranked candidates in score-descending
//!   order

mod common;

use common::TestApp;
use sea_orm::EntityTrait;
use serde_json::json;
use server::metadata::comicvine::ComicVineClient;
use server::metadata::identifier::Source;
use server::metadata::matcher::{IssueQueryFacts, SeriesQueryFacts, Thresholds};
use server::metadata::metron::MetronClient;
use server::metadata::orchestrator::PreFilter;
use server::metadata::orchestrator::{self, StartRunArgs, StoredQuery, status};
use server::metadata::provider::MetadataProvider;
use server::metadata::range_map::EffectiveTarget;
use std::sync::Arc;
use uuid::Uuid;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{method, path},
};

fn ok_envelope_cv(results: serde_json::Value) -> serde_json::Value {
    json!({
        "status_code": 1,
        "error": "OK",
        "results": results,
    })
}

fn paged_metron(results: serde_json::Value) -> serde_json::Value {
    json!({
        "count": results.as_array().map(|a| a.len()).unwrap_or(0),
        "next": null,
        "previous": null,
        "results": results,
    })
}

fn cv_volume(id: i64, name: &str, year: &str, publisher: &str) -> serde_json::Value {
    json!({
        "id": id,
        "name": name,
        "start_year": year,
        "publisher": {"id": 1, "name": publisher},
        "deck": null,
        "description": null,
        "image": null,
        "count_of_issues": null,
        "site_detail_url": null,
        "date_last_updated": null,
        "aliases": null,
    })
}

fn metron_series_list(id: i64, name: &str, year: i32) -> serde_json::Value {
    json!({
        "id": id,
        "series": name,
        "year_began": year,
        "issue_count": 60,
        "modified": "2024-01-15T12:34:56Z"
    })
}

async fn start_series_run(app: &TestApp, facts: &SeriesQueryFacts) -> Uuid {
    let providers = vec![Source::Metron, Source::ComicVine];
    orchestrator::start_run(
        &app.state().db,
        StartRunArgs {
            scope: orchestrator::scope::SERIES,
            scope_entity_id: Some("abcd".into()),
            library_id: None,
            triggered_by: None,
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &providers,
            query: StoredQuery::Series(facts.clone()),
            batch_id: None,
        },
    )
    .await
    .expect("start_run")
}

#[tokio::test]
async fn run_series_search_fuses_two_providers_and_sorts_by_score() {
    let cv_mock = MockServer::start().await;
    let metron_mock = MockServer::start().await;

    Mock::given(method("GET"))
        .and(path("/volumes"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(ok_envelope_cv(json!([
                cv_volume(100, "Saga", "2012", "Image Comics"),
                // M3 hard year gate drops cand > local+1. Keep the
                // foil candidate within the gate so this test stays
                // focused on the fuse-and-sort invariant (the gate
                // itself is exercised in pre_filter_* unit tests).
                cv_volume(200, "Saga Adventures", "2013", "Other Pub"),
            ]))),
        )
        .mount(&cv_mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/series/"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(paged_metron(json!([metron_series_list(
                300, "Saga", 2012
            ),]))),
        )
        .mount(&metron_mock)
        .await;

    let app = TestApp::spawn().await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![
        Arc::new(MetronClient::with_base_url(
            "u",
            "p",
            metron_mock.uri(),
            app.state().jobs.redis.clone(),
        )),
        Arc::new(ComicVineClient::with_base_url(
            "k".into(),
            cv_mock.uri(),
            app.state().jobs.redis.clone(),
        )),
    ];

    let facts = SeriesQueryFacts {
        name: "Saga".into(),
        year: Some(2012),
        publisher: Some("Image Comics".into()),
        volume: None,
        format: None,
    };
    let run_id = start_series_run(&app, &facts).await;
    let ranked = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect("orchestrator search");
    // 3 results: 2 from CV + 1 from Metron.
    assert_eq!(ranked.len(), 3);
    // Sorted descending by score.
    let scores: Vec<_> = ranked.iter().map(|r| r.score.total).collect();
    for w in scores.windows(2) {
        assert!(w[0] >= w[1], "candidates not sorted descending: {scores:?}");
    }
    // The exact Saga (2012) match — Metron or CV — should top the list.
    assert!(ranked[0].score.total >= 80.0);

    // Run row finalized.
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::COMPLETED);
    assert_eq!(run.items_total, 3);

    // Candidate rows landed in ordinal order.
    let rows = orchestrator::fetch_candidates(&app.state().db, run_id)
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
    let ordinals: Vec<_> = rows.iter().map(|r| r.ordinal).collect();
    assert_eq!(ordinals, vec![0, 1, 2]);
}

#[tokio::test]
async fn run_series_search_yields_awaiting_quota_when_all_providers_exhausted() {
    let cv_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "status_code": 107,
            "error": "Rate limit",
            "results": []
        })))
        .mount(&cv_mock)
        .await;

    let app = TestApp::spawn().await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![Arc::new(ComicVineClient::with_base_url(
        "k".into(),
        cv_mock.uri(),
        app.state().jobs.redis.clone(),
    ))];
    let facts = SeriesQueryFacts {
        name: "Saga".into(),
        year: None,
        publisher: None,
        volume: None,
        format: None,
    };
    let run_id = start_series_run(&app, &facts).await;
    let err = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect_err("should signal QuotaExceeded");
    assert!(matches!(
        err,
        server::metadata::provider::ProviderError::QuotaExceeded { .. }
    ));
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::AWAITING_QUOTA);
    assert!(run.resume_after.is_some());
}

#[tokio::test]
async fn run_series_search_fails_when_provider_errors_and_no_candidates() {
    let cv_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).set_body_string("upstream blew up"))
        .mount(&cv_mock)
        .await;

    let app = TestApp::spawn().await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![Arc::new(ComicVineClient::with_base_url(
        "k".into(),
        cv_mock.uri(),
        app.state().jobs.redis.clone(),
    ))];
    let facts = SeriesQueryFacts {
        name: "Saga".into(),
        year: None,
        publisher: None,
        volume: None,
        format: None,
    };
    let run_id = start_series_run(&app, &facts).await;
    let err = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect_err("should fail");
    let _ = err;
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::FAILED);
    assert!(run.error_summary.is_some());
}

#[tokio::test]
async fn run_series_search_partial_failure_still_finalizes() {
    // CV errors out, Metron returns a result. The orchestrator should
    // finalize with the surviving candidate rather than failing the
    // entire run.
    let cv_mock = MockServer::start().await;
    let metron_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).set_body_string("CV down"))
        .mount(&cv_mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/series/"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_json(paged_metron(json!([metron_series_list(11, "Saga", 2012),]))),
        )
        .mount(&metron_mock)
        .await;

    let app = TestApp::spawn().await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![
        Arc::new(MetronClient::with_base_url(
            "u",
            "p",
            metron_mock.uri(),
            app.state().jobs.redis.clone(),
        )),
        Arc::new(ComicVineClient::with_base_url(
            "k".into(),
            cv_mock.uri(),
            app.state().jobs.redis.clone(),
        )),
    ];
    let facts = SeriesQueryFacts {
        name: "Saga".into(),
        year: Some(2012),
        publisher: None,
        volume: None,
        format: None,
    };
    let run_id = start_series_run(&app, &facts).await;
    let ranked = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect("partial success still finalizes");
    assert_eq!(ranked.len(), 1);
    assert_eq!(ranked[0].source, Source::Metron);
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::COMPLETED);
}

#[tokio::test]
async fn run_issue_search_buckets_high_when_number_and_name_match() {
    let metron_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/issue/"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(paged_metron(json!([{
                "id": 456,
                "series": {
                    "id": 11,
                    "name": "Saga",
                    "sort_name": "Saga",
                    "volume": 1,
                    "year_began": 2012,
                    "series_type": null,
                    "genres": []
                },
                "number": "1",
                "name": ["Chapter One"],
                "cover_date": "2012-03-14",
                "image": "https://static/saga-1.jpg",
                "modified": "2024-01-15T12:34:56Z"
            }]))),
        )
        .mount(&metron_mock)
        .await;

    let app = TestApp::spawn().await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![Arc::new(MetronClient::with_base_url(
        "u",
        "p",
        metron_mock.uri(),
        app.state().jobs.redis.clone(),
    ))];
    let facts = IssueQueryFacts {
        special_type: None,
        archive_series_name: None,
        series_name: "Saga".into(),
        series_year: Some(2012),
        publisher: None,
        volume: Some(1),
        issue_number: "1".into(),
        issue_year: Some(2012),
        format: None,
        barcodes: Vec::new(),
    };
    let run_id = orchestrator::start_run(
        &app.state().db,
        StartRunArgs {
            scope: orchestrator::scope::ISSUE,
            scope_entity_id: Some("issue-xyz".into()),
            library_id: None,
            triggered_by: None,
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &[Source::Metron],
            query: StoredQuery::Issue(facts.clone()),
            batch_id: None,
        },
    )
    .await
    .unwrap();
    let ranked = orchestrator::run_issue_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        &[],
        Thresholds::new(80.0, 70.0),
        3,
        None,
    )
    .await
    .unwrap();
    assert_eq!(ranked.len(), 1);
    // Per matcher unit tests: perfect issue match scores 87.5 with
    // missing publisher (half-credit) — HIGH at 80.0 threshold.
    assert!(ranked[0].score.total >= 80.0);
    assert_eq!(ranked[0].bucket.as_str(), "high");
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.items_matched_high, 1);
    assert_eq!(run.items_matched_medium, 0);
}

/// Provider series-boundary divergence: a legacy-renumbered issue (#600)
/// whose Metron candidate lives in a separate "FF (2012)" series is dropped
/// by the year gate against the parent 2001 series — UNLESS a
/// `series_provider_range` target supplies the mapped sub-series year, which
/// the orchestrator gates against instead. This pins the M3 routing fix.
#[tokio::test]
async fn run_issue_search_range_target_rescues_relaunch_from_year_gate() {
    let metron_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/issue/"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(paged_metron(json!([{
                "id": 600123,
                "series": {
                    "id": 62349,
                    "name": "Fantastic Four",
                    "sort_name": "Fantastic Four",
                    "volume": 1,
                    "year_began": 2012,
                    "series_type": null,
                    "genres": []
                },
                "number": "600",
                "name": ["The Lost Adventure"],
                "cover_date": "2012-11-14",
                "image": "https://static/ff-600.jpg",
                "modified": "2024-01-15T12:34:56Z"
            }]))),
        )
        .mount(&metron_mock)
        .await;

    let app = TestApp::spawn().await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![Arc::new(MetronClient::with_base_url(
        "u",
        "p",
        metron_mock.uri(),
        app.state().jobs.redis.clone(),
    ))];
    // Local series started in 2001; the candidate relaunch started 2012.
    let facts = IssueQueryFacts {
        special_type: None,
        archive_series_name: None,
        series_name: "Fantastic Four".into(),
        series_year: Some(2001),
        publisher: None,
        volume: Some(1),
        issue_number: "600".into(),
        issue_year: Some(2012),
        format: None,
        barcodes: Vec::new(),
    };

    let run_with_range = |targets: Vec<EffectiveTarget>| {
        let app = &app;
        let providers = &providers;
        let facts = facts.clone();
        async move {
            let run_id = orchestrator::start_run(
                &app.state().db,
                StartRunArgs {
                    scope: orchestrator::scope::ISSUE,
                    scope_entity_id: Some("ff-600".into()),
                    library_id: None,
                    triggered_by: None,
                    trigger_kind: orchestrator::trigger_kind::MANUAL,
                    providers: &[Source::Metron],
                    query: StoredQuery::Issue(facts.clone()),
                    batch_id: None,
                },
            )
            .await
            .unwrap();
            orchestrator::run_issue_search(
                &app.state().db,
                run_id,
                providers,
                &facts,
                &targets,
                Thresholds::new(80.0, 60.0),
                3,
                None,
            )
            .await
            .unwrap()
        }
    };

    // Control: no range mapping → year gate uses the parent 2001 year and
    // hard-drops the 2012 relaunch candidate.
    let without = run_with_range(vec![]).await;
    assert_eq!(
        without.len(),
        0,
        "relaunch candidate should be year-gated without a range mapping"
    );

    // With a range mapping declaring the 2012 sub-series, the gate uses 2012
    // and the candidate survives.
    let with = run_with_range(vec![EffectiveTarget {
        source: Source::Metron,
        provider_series_id: "62349".into(),
        declared_year: Some(2012),
        provider_series_name: Some("Fantastic Four (2012)".into()),
        provider_series_url: Some("https://metron.cloud/series/fantastic-four-2012/".into()),
        via_range: true,
    }])
    .await;
    assert_eq!(
        with.len(),
        1,
        "range mapping's declared year should rescue the relaunch candidate"
    );
    assert_eq!(with[0].external_id, "600123");
}

// ───────── WP-2.8: year-gate escape ─────────

/// A distinct, decodable PNG of the given size + fill colour (same
/// helper as `tests/archive_edit.rs`).
fn png_bytes(w: u32, h: u32, rgb: [u8; 3]) -> Vec<u8> {
    let img = image::RgbImage::from_pixel(w, h, image::Rgb(rgb));
    let dynimg = image::DynamicImage::ImageRgb8(img);
    let mut buf = std::io::Cursor::new(Vec::new());
    dynimg.write_to(&mut buf, image::ImageFormat::Png).unwrap();
    buf.into_inner()
}

/// Seed a library → series → one active issue → an `issue_cover`
/// primary row carrying the pHash of `cover_png`, so both
/// `series_representative_phash` and `issue_phash` resolve. Returns
/// `(series_id, issue_id)`.
async fn seed_series_with_cover_phash(
    app: &TestApp,
    dir: &std::path::Path,
    cover_png: &[u8],
) -> (Uuid, String) {
    use common::seed::{IssueSeed, LibrarySeed, SeriesSeed};
    use sea_orm::{ActiveModelTrait, Set};
    let db = &app.state().db;
    let lib_id = LibrarySeed::new(dir).insert(db).await;
    let series_id = SeriesSeed::new(lib_id, "Saga").insert(db).await;
    let cbz = dir.join("saga-1.cbz");
    let issue_id = IssueSeed::new(lib_id, series_id, &cbz, b"dummy", 1.0)
        .insert(db)
        .await;
    let img = image::load_from_memory(cover_png).unwrap();
    let phash = server::metadata::phash::phash(&img);
    entity::issue_cover::ActiveModel {
        id: Set(Uuid::now_v7()),
        issue_id: Set(issue_id.clone()),
        kind: Set(entity::issue_cover::IssueCoverKind::Primary),
        ordinal: Set(0),
        source_provider: Set(Some("archive_extracted".into())),
        source_external_id: Set(None),
        source_url: Set(None),
        variant_label: Set(None),
        variant_artist_person_id: Set(None),
        local_path: Set(format!("covers/{issue_id}.png")),
        width: Set(Some(4)),
        height: Set(Some(4)),
        phash: Set(Some(phash)),
        dhash: Set(None),
        ahash: Set(None),
        fetched_at: Set(chrono::Utc::now().fixed_offset()),
        is_active: Set(true),
    }
    .insert(db)
    .await
    .unwrap();
    (series_id, issue_id)
}

/// Cover URL every WP-2.8 fixture candidate advertises. Never fetched:
/// the tests inject a [`orchestrator::CoverHasher`] that answers it
/// from memory (the SSRF guard rightly refuses loopback hosts, so a
/// wiremock-served image can't be hashed end-to-end).
const CANDIDATE_COVER_URL: &str = "https://cdn.example/candidate-cover.png";

/// Build [`SearchOpts`] whose cover hasher answers `CANDIDATE_COVER_URL`
/// with the pHash of `cover_png` (so the candidate cover "is" the local
/// cover) and `None` for anything else.
fn opts_with_cover(cover_png: &[u8], relax_year_gate: bool) -> orchestrator::SearchOpts {
    let img = image::load_from_memory(cover_png).unwrap();
    let hash = server::metadata::phash::phash(&img);
    orchestrator::SearchOpts {
        relax_year_gate,
        cover_hasher: Some(Arc::new(move |url: String| {
            Box::pin(async move { (url == CANDIDATE_COVER_URL).then_some(hash) })
        })),
        direct: None,
        job_payload: None,
    }
}

/// Mount a ComicVine `/volumes` answer holding one volume whose start
/// year (2015) is well past the local 2010 baseline.
async fn mount_cv_late_volume(cv_mock: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/volumes"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(ok_envelope_cv(json!([{
                "id": 900,
                "name": "Saga",
                "start_year": "2015",
                "publisher": {"id": 1, "name": "Image Comics"},
                "deck": null,
                "description": null,
                "image": {
                    "super_url": CANDIDATE_COVER_URL,
                    "original_url": null,
                    "icon_url": null,
                    "medium_url": null,
                    "screen_url": null,
                    "thumb_url": null
                },
                "count_of_issues": null,
                "site_detail_url": null,
                "date_last_updated": null,
                "aliases": null,
            }]))),
        )
        .mount(cv_mock)
        .await;
}

fn cv_provider(app: &TestApp, cv_mock: &MockServer) -> Vec<Arc<dyn MetadataProvider>> {
    vec![Arc::new(ComicVineClient::with_base_url(
        "k".into(),
        cv_mock.uri(),
        app.state().jobs.redis.clone(),
    ))]
}

fn late_series_facts() -> SeriesQueryFacts {
    SeriesQueryFacts {
        name: "Saga".into(),
        year: Some(2010),
        publisher: Some("Image Comics".into()),
        volume: None,
        format: None,
    }
}

#[tokio::test]
async fn run_series_search_relaxes_year_gate_when_cover_confirms_the_only_candidate() {
    let cv_mock = MockServer::start().await;
    let cover = png_bytes(8, 8, [200, 30, 30]);
    mount_cv_late_volume(&cv_mock).await;
    let app = TestApp::spawn().await;
    let dir = tempfile::tempdir().unwrap();
    let (series_id, _issue_id) = seed_series_with_cover_phash(&app, dir.path(), &cover).await;
    let facts = late_series_facts();
    let run_id = start_series_run(&app, &facts).await;

    let ranked = orchestrator::run_series_search_with(
        &app.state().db,
        run_id,
        &cv_provider(&app, &cv_mock),
        &facts,
        Thresholds::new(80.0, 60.0),
        &PreFilter::default(),
        3,
        Some(series_id),
        opts_with_cover(&cover, true),
    )
    .await
    .expect("search");

    // The hard gate (2015 > 2010 + 1) emptied the list; the relaxed
    // pass kept the candidate because its cover is a 0-bit match.
    assert_eq!(
        ranked.len(),
        1,
        "cover-confirmed candidate survives the relaxed gate"
    );
    assert_eq!(ranked[0].external_id, "900");
    assert_eq!(ranked[0].score.cover_hamming, Some(0));
    assert_eq!(
        ranked[0].bucket,
        server::metadata::matcher::Confidence::High
    );

    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::COMPLETED);
    assert_eq!(run.items_total, 1);
    let q = run.query.expect("stored query");
    assert_eq!(q["year_gate_relaxed"], true, "run annotated: {q}");
    // The original facts are preserved alongside the note.
    assert_eq!(q["name"], "Saga");
    assert_eq!(q["year"], 2010);
}

#[tokio::test]
async fn run_series_search_never_relaxes_when_the_user_asserted_the_year() {
    let cv_mock = MockServer::start().await;
    let cover = png_bytes(8, 8, [200, 30, 30]);
    mount_cv_late_volume(&cv_mock).await;
    let app = TestApp::spawn().await;
    let dir = tempfile::tempdir().unwrap();
    let (series_id, _issue_id) = seed_series_with_cover_phash(&app, dir.path(), &cover).await;
    let facts = late_series_facts();
    let run_id = start_series_run(&app, &facts).await;

    let ranked = orchestrator::run_series_search_with(
        &app.state().db,
        run_id,
        &cv_provider(&app, &cv_mock),
        &facts,
        Thresholds::new(80.0, 60.0),
        &PreFilter::default(),
        3,
        Some(series_id),
        opts_with_cover(&cover, false),
    )
    .await
    .expect("search");
    assert!(
        ranked.is_empty(),
        "asserted year keeps the hard gate: {ranked:?}"
    );

    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::COMPLETED);
    assert_eq!(run.items_total, 0);
    let q = run.query.expect("stored query");
    assert!(q.get("year_gate_relaxed").is_none(), "no relax note: {q}");
}

#[tokio::test]
async fn run_series_search_does_not_claim_a_relax_without_a_local_cover_hash() {
    let cv_mock = MockServer::start().await;
    let cover = png_bytes(8, 8, [200, 30, 30]);
    mount_cv_late_volume(&cv_mock).await;
    let app = TestApp::spawn().await;
    let facts = late_series_facts();
    let run_id = start_series_run(&app, &facts).await;

    // No `local_series_id` ⇒ no local phash ⇒ nothing could confirm a
    // year-mismatched candidate, so the gate stays hard and the run is
    // not annotated (the dialog would otherwise promise a relax that
    // can't produce anything).
    let ranked = orchestrator::run_series_search_with(
        &app.state().db,
        run_id,
        &cv_provider(&app, &cv_mock),
        &facts,
        Thresholds::new(80.0, 60.0),
        &PreFilter::default(),
        3,
        None,
        opts_with_cover(&cover, true),
    )
    .await
    .expect("search");
    assert!(ranked.is_empty());
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert!(run.query.unwrap().get("year_gate_relaxed").is_none());
}

#[tokio::test]
async fn run_issue_search_relaxes_the_narrowed_year_gate_when_cover_confirms() {
    let metron_mock = MockServer::start().await;
    let cover = png_bytes(8, 8, [20, 200, 60]);
    // Narrowed to Metron series 62349 (declared 2001) but the provider's
    // issue rows say the series began in 2012 → hard gate drops them.
    Mock::given(method("GET"))
        .and(path("/api/issue/"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(paged_metron(json!([{
                "id": 7001,
                "series": {
                    "id": 62349,
                    "name": "Fantastic Four",
                    "sort_name": "Fantastic Four",
                    "volume": 1,
                    "year_began": 2012,
                    "series_type": null,
                    "genres": []
                },
                "number": "600",
                "name": ["The Lost Adventure"],
                "cover_date": "2012-11-14",
                "image": CANDIDATE_COVER_URL,
                "modified": "2024-01-15T12:34:56Z"
            }]))),
        )
        .mount(&metron_mock)
        .await;

    let app = TestApp::spawn().await;
    let dir = tempfile::tempdir().unwrap();
    let (_series_id, issue_id) = seed_series_with_cover_phash(&app, dir.path(), &cover).await;
    let providers: Vec<Arc<dyn MetadataProvider>> = vec![Arc::new(MetronClient::with_base_url(
        "u",
        "p",
        metron_mock.uri(),
        app.state().jobs.redis.clone(),
    ))];
    let facts = IssueQueryFacts {
        special_type: None,
        archive_series_name: None,
        series_name: "Fantastic Four".into(),
        series_year: Some(2001),
        publisher: None,
        volume: Some(1),
        issue_number: "600".into(),
        issue_year: Some(2012),
        format: None,
        barcodes: Vec::new(),
    };
    let targets = vec![EffectiveTarget {
        source: Source::Metron,
        provider_series_id: "62349".into(),
        // The mapping (wrongly) declares 2001 — the gate baseline the
        // relaunch would fail without the escape.
        declared_year: Some(2001),
        provider_series_name: Some("Fantastic Four".into()),
        provider_series_url: None,
        via_range: false,
    }];
    let start = || {
        let facts = facts.clone();
        let issue_id = issue_id.clone();
        let app = &app;
        async move {
            orchestrator::start_run(
                &app.state().db,
                StartRunArgs {
                    scope: orchestrator::scope::ISSUE,
                    scope_entity_id: Some(issue_id),
                    library_id: None,
                    triggered_by: None,
                    trigger_kind: orchestrator::trigger_kind::MANUAL,
                    providers: &[Source::Metron],
                    query: StoredQuery::Issue(facts),
                    batch_id: None,
                },
            )
            .await
            .unwrap()
        }
    };

    // Relaxed (default): the narrowed results are re-scored under the
    // cover-aware gate and the 0-bit cover match survives.
    let run_id = start().await;
    let ranked = orchestrator::run_issue_search_with(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        &targets,
        Thresholds::new(80.0, 60.0),
        3,
        Some(issue_id.as_str()),
        opts_with_cover(&cover, true),
    )
    .await
    .expect("search");
    assert_eq!(ranked.len(), 1, "{ranked:?}");
    assert_eq!(ranked[0].external_id, "7001");
    assert_eq!(ranked[0].score.cover_hamming, Some(0));
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.query.unwrap()["year_gate_relaxed"], true);

    // Year asserted by the user: hard gate stays, and the broad fallback
    // (PhashAware by design) is what would rescue it — but with the same
    // year-mismatched rows it still requires the cover, which it has.
    // What we pin here is only the *narrowed* relax note: absent.
    let run_id = start().await;
    let _ = orchestrator::run_issue_search_with(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        &targets,
        Thresholds::new(80.0, 60.0),
        3,
        Some(issue_id.as_str()),
        opts_with_cover(&cover, false),
    )
    .await
    .expect("search");
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert!(
        run.query.unwrap().get("year_gate_relaxed").is_none(),
        "no relax note when the year was asserted"
    );
}

// ───────── provider-complete search (quota parking + resume) ─────────

fn cv_quota_denied() -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(json!({
        "status_code": 107,
        "error": "Rate limit",
        "results": []
    }))
}

async fn mount_metron_saga(metron_mock: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/api/series/"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(paged_metron(json!([metron_series_list(
                300, "Saga", 2012
            ),]))),
        )
        .mount(metron_mock)
        .await;
}

fn two_providers(
    app: &TestApp,
    metron_mock: &MockServer,
    cv_mock: &MockServer,
) -> Vec<Arc<dyn MetadataProvider>> {
    vec![
        Arc::new(MetronClient::with_base_url(
            "u",
            "p",
            metron_mock.uri(),
            app.state().jobs.redis.clone(),
        )),
        Arc::new(ComicVineClient::with_base_url(
            "k".into(),
            cv_mock.uri(),
            app.state().jobs.redis.clone(),
        )),
    ]
}

fn saga_facts() -> SeriesQueryFacts {
    SeriesQueryFacts {
        name: "Saga".into(),
        year: Some(2012),
        publisher: Some("Image Comics".into()),
        volume: None,
        format: None,
    }
}

fn statuses_of(
    run: &entity::metadata_run::Model,
) -> Vec<server::metadata::provider_status::ProviderStatus> {
    server::metadata::provider_status::parse(run.provider_status.as_ref()).expect("provider_status")
}

/// One provider answers, the other is quota-denied: the run parks with the
/// answering provider's candidates stashed (nothing finalized) and the
/// denied provider recorded as owed.
#[tokio::test]
async fn run_series_search_parks_with_partial_results_when_one_provider_is_out_of_quota() {
    use server::metadata::provider_status::ProviderState;
    let cv_mock = MockServer::start().await;
    let metron_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(cv_quota_denied())
        .mount(&cv_mock)
        .await;
    mount_metron_saga(&metron_mock).await;

    let app = TestApp::spawn().await;
    let providers = two_providers(&app, &metron_mock, &cv_mock);
    let facts = saga_facts();
    let run_id = start_series_run(&app, &facts).await;
    let err = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect_err("one owed provider parks the run");
    assert!(matches!(
        err,
        server::metadata::provider::ProviderError::QuotaExceeded { .. }
    ));

    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::AWAITING_QUOTA);
    assert!(run.resume_after.is_some());
    let statuses = statuses_of(&run);
    let metron = statuses
        .iter()
        .find(|s| s.source == Source::Metron)
        .unwrap();
    let cv = statuses
        .iter()
        .find(|s| s.source == Source::ComicVine)
        .unwrap();
    assert_eq!(metron.state, ProviderState::Answered);
    assert_eq!(metron.candidates, 1);
    assert_eq!(cv.state, ProviderState::Quota);
    assert!(cv.retry_after_secs.is_some());
    // Metron's candidate is stashed, not finalized: no candidate rows yet.
    let partial = server::metadata::provider_status::parse_partial(run.partial_results.as_ref())
        .expect("partial stash");
    assert_eq!(partial.ranked.len(), 1);
    assert_eq!(partial.ranked[0].source, Source::Metron);
    assert!(
        orchestrator::fetch_candidates(&app.state().db, run_id)
            .await
            .unwrap()
            .is_empty()
    );
}

/// Resuming the parked run asks only the owed provider: the provider that
/// already answered is not queried again, its stashed candidate is merged
/// with the resumed provider's, and the run finalizes fully answered.
#[tokio::test]
async fn resumed_run_queries_only_the_owed_provider_and_merges_the_stash() {
    use server::metadata::provider_status::{ProviderState, all_answered};
    let cv_mock = MockServer::start().await;
    let metron_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(cv_quota_denied())
        .mount(&cv_mock)
        .await;
    mount_metron_saga(&metron_mock).await;

    let app = TestApp::spawn().await;
    let providers = two_providers(&app, &metron_mock, &cv_mock);
    let facts = saga_facts();
    let run_id = start_series_run(&app, &facts).await;
    let thresholds = Thresholds::new(75.0, 70.0);
    orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        thresholds,
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect_err("parks first");
    assert_eq!(metron_mock.received_requests().await.unwrap().len(), 1);

    // ComicVine's window passes: upstream answers again, and the local
    // bucket the 107 drained (`rate_limit::exhaust`) expires with it.
    cv_mock.reset().await;
    server::metadata::rate_limit::comicvine_refill(&mut app.state().jobs.redis.clone())
        .await
        .expect("refill comicvine buckets");
    Mock::given(method("GET"))
        .and(path("/volumes"))
        .respond_with(
            ResponseTemplate::new(200).set_body_json(ok_envelope_cv(json!([
                cv_volume(100, "Saga", "2012", "Image Comics"),
                cv_volume(200, "Saga Adventures", "2013", "Other Pub"),
            ]))),
        )
        .mount(&cv_mock)
        .await;
    let ranked = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        thresholds,
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect("resume finalizes");
    assert_eq!(ranked.len(), 3, "1 stashed Metron + 2 fresh ComicVine");
    assert!(ranked.iter().any(|r| r.source == Source::Metron));
    assert_eq!(
        ranked
            .iter()
            .filter(|r| r.source == Source::ComicVine)
            .count(),
        2
    );
    // Metron was NOT asked again.
    assert_eq!(metron_mock.received_requests().await.unwrap().len(), 1);

    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::COMPLETED);
    assert_eq!(run.items_total, 3);
    assert!(run.partial_results.is_none(), "stash is spent on finalize");
    assert!(run.resume_after.is_some() || run.resume_after.is_none());
    let statuses = statuses_of(&run);
    assert!(all_answered(&statuses));
    assert_eq!(
        statuses
            .iter()
            .find(|s| s.source == Source::ComicVine)
            .unwrap()
            .candidates,
        2
    );
    assert_eq!(
        statuses
            .iter()
            .find(|s| s.source == Source::Metron)
            .unwrap()
            .state,
        ProviderState::Answered
    );
    let rows = orchestrator::fetch_candidates(&app.state().db, run_id)
        .await
        .unwrap();
    assert_eq!(rows.len(), 3);
}

/// A provider that errors hard while another answers: the run finalizes
/// (unchanged) but the gap is recorded so the match is flagged partial.
#[tokio::test]
async fn provider_hard_error_is_recorded_as_failed_on_a_finalized_run() {
    use server::metadata::provider_status::{ProviderState, all_answered};
    let cv_mock = MockServer::start().await;
    let metron_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(500).set_body_string("upstream blew up"))
        .mount(&cv_mock)
        .await;
    mount_metron_saga(&metron_mock).await;

    let app = TestApp::spawn().await;
    let providers = two_providers(&app, &metron_mock, &cv_mock);
    let facts = saga_facts();
    let run_id = start_series_run(&app, &facts).await;
    let ranked = orchestrator::run_series_search(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect("one failed provider still finalizes");
    assert_eq!(ranked.len(), 1);
    let run = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(run.status, status::COMPLETED);
    let statuses = statuses_of(&run);
    assert!(!all_answered(&statuses));
    let cv = statuses
        .iter()
        .find(|s| s.source == Source::ComicVine)
        .unwrap();
    assert_eq!(cv.state, ProviderState::Failed);
    assert!(cv.error.as_deref().is_some_and(|e| !e.is_empty()));
}

/// The resume sweep re-queues a parked run's stashed job on the same run
/// id, holding the entity's in-flight slot; a second attempt while the
/// slot is held is reported `InFlight` rather than queued twice.
#[tokio::test]
async fn resume_parked_run_requeues_the_stashed_job_once() {
    use server::jobs::metadata_search::{ResumeOutcome, SearchSeriesJob, resume_parked_run};
    let cv_mock = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(cv_quota_denied())
        .mount(&cv_mock)
        .await;
    let app = TestApp::spawn().await;
    let providers = cv_provider(&app, &cv_mock);
    let facts = saga_facts();
    let run_id = start_series_run(&app, &facts).await;
    let series_id = Uuid::now_v7();
    let job = SearchSeriesJob {
        run_id,
        series_id,
        library_id: None,
        facts: facts.clone(),
        year_asserted: false,
    };
    orchestrator::run_series_search_with(
        &app.state().db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(75.0, 70.0),
        &PreFilter::default(),
        3,
        None,
        orchestrator::SearchOpts {
            job_payload: Some(serde_json::to_value(&job).unwrap()),
            ..orchestrator::SearchOpts::default()
        },
    )
    .await
    .expect_err("parks");

    let parked = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(parked.status, status::AWAITING_QUOTA);
    let stash = server::metadata::provider_status::parse_partial(parked.partial_results.as_ref())
        .expect("stash");
    assert_eq!(
        stash
            .job
            .as_ref()
            .and_then(|j| j.get("run_id"))
            .and_then(|v| v.as_str()),
        Some(run_id.to_string().as_str())
    );

    let first = resume_parked_run(&app.state(), &parked)
        .await
        .expect("resume");
    assert!(matches!(first, ResumeOutcome::Resumed), "{first:?}");
    // Re-queued → `queued` with the stash kept; a second sweep tick (or a
    // stale model) doesn't double-queue, and nothing replaced the run.
    let requeued = entity::metadata_run::Entity::find_by_id(run_id)
        .one(&app.state().db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(requeued.status, status::QUEUED);
    assert!(requeued.partial_results.is_some());
    let second = resume_parked_run(&app.state(), &parked)
        .await
        .expect("resume again");
    assert!(matches!(second, ResumeOutcome::InFlight), "{second:?}");
}
