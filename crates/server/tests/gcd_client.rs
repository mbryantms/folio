//! Grand Comics Database client integration tests.
//!
//! Two kinds of upstream:
//!
//! - [`FakeGcd`] (`tests/common/gcd.rs`) filters in-memory rows the way
//!   GCD's API v2 does: searches, listings, request counts.
//! - Bodies under `tests/fixtures/gcd/` are **recorded** responses from
//!   `https://www.comics.org/api/v2/` (2026-12-30), cover-URL signatures
//!   removed: the detail mapping runs on real records. GCD data is
//!   CC BY-SA 4.0 — <https://www.comics.org/>.
//!
//! | fixture | upstream route |
//! |---|---|
//! | `series_{1482,17010,63051}.json` | `/series/{id}/` (Fantastic Four 1961, Invincible 2003, Saga) |
//! | `issue_{16556,276819}.json` | `/issues/{id}/` (Fantastic Four #1, Invincible #1) |
//! | `story_{16556,276819}.json` | `/stories/{id}/`, the main story of each |
//! | `v1_issue_{16556,276819}.json` | the same issues from v1, `/api/issue/{id}/` (2026-10-01) |
//! | `issues_{1482,17010}_n1.json` | `/issues/?series={id}&number=1` (base + variants) |

mod common;

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use common::TestApp;
use common::gcd::{FakeGcd, issue_row, series_row, v2_requests};
use common::seed::{IssueSeed, LibrarySeed, SeriesSeed};
use entity::{series_external_relationship, series_relationship_suggestion};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use serde_json::{Value, json};
use server::jobs::metadata_apply::{apply_issue_inline, apply_series_inline};
use server::jobs::relationship_suggest;
use server::metadata::apply::{ApplyArgs, ApplyMode};
use server::metadata::cache::Validators;
use server::metadata::gcd::GcdClient;
use server::metadata::identifier::{Identifier, Source};
use server::metadata::matcher::{IssueQueryFacts, SeriesQueryFacts, Thresholds};
use server::metadata::orchestrator::{self, PreFilter, StartRunArgs, StoredQuery};
use server::metadata::provider::{
    ConditionalFetch, IssueListOpts, IssueQuery, MetadataProvider, ProviderError, SeriesQuery,
};
use server::metadata::rate_limit;
use server::metadata::writers::{CoverOverwritePolicy, SetBy, set_external_id};
use tempfile::tempdir;
use tower::ServiceExt;
use uuid::Uuid;
use wiremock::{
    Mock, MockServer, ResponseTemplate,
    matchers::{basic_auth, header_exists, method, path, query_param},
};

// ────────────────────── fixtures ──────────────────────

fn fixture(name: &str) -> Value {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures/gcd")
        .join(format!("{name}.json"));
    let raw = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    serde_json::from_str(&raw).expect("fixture JSON")
}

fn empty_page() -> Value {
    json!({"count": 0, "next": null, "previous": null, "results": []})
}

/// Every recorded record, behind the fake's filters.
fn recorded() -> FakeGcd {
    let rows = |name: &str| fixture(name)["results"].as_array().unwrap().clone();
    let mut fake = FakeGcd::new()
        .with_rows(fixture("series_1482"), rows("issues_1482_n1"))
        .with_rows(fixture("series_17010"), rows("issues_17010_n1"))
        .with_rows(fixture("series_63051"), Vec::new());
    for id in ["16556", "276819"] {
        fake = fake.with_record(&format!("issues/{id}"), fixture(&format!("issue_{id}")));
        let story = fixture(&format!("story_{id}"));
        fake = fake.with_record(&format!("stories/{}", story["id"]), story);
    }
    fake
}

/// The recorded upstream: v2, and the two issues v1 also answers for.
async fn mount_recorded(mock: &MockServer) {
    recorded().mount(mock).await;
    for id in ["16556", "276819"] {
        Mock::given(method("GET"))
            .and(path(format!("/api/issue/{id}/")))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(fixture(&format!("v1_issue_{id}"))),
            )
            .mount(mock)
            .await;
    }
}

fn client(app: &TestApp, mock: &MockServer) -> GcdClient {
    GcdClient::with_base_url(
        "gcd-user",
        "gcd-pass",
        mock.uri(),
        app.state().jobs.redis.clone(),
    )
}

// ────────────────────── searches ──────────────────────

fn series_query(name: &str, year: Option<i32>) -> SeriesQuery {
    SeriesQuery {
        name: name.into(),
        year,
        publisher: None,
        limit: 25,
    }
}

fn issue_query(series_id: Option<&str>, name: &str, number: &str) -> IssueQuery {
    IssueQuery {
        series_external_id: series_id.map(str::to_owned),
        series_name: Some(name.into()),
        series_year: None,
        issue_number: number.into(),
        cover_year: None,
        barcodes: Vec::new(),
        limit: 10,
    }
}

fn issues(rows: &[(&str, &str)]) -> Vec<(String, String)> {
    rows.iter()
        .map(|(n, d)| ((*n).to_owned(), (*d).to_owned()))
        .collect()
}

/// A series whose #1 has a cover and two variants, one with its own scan.
fn avengers() -> FakeGcd {
    let series = series_row(70463, "New Avengers", 2013, 2);
    let cover = |id: u32| {
        json!(format!(
            "https://files1.comics.org/img/gcd/covers_by_id/888/w400/{id}.jpg?verify=1798667586-tok%3D"
        ))
    };
    let mut base = issue_row(&series, 1000, "1", "2013-03-00");
    base["cover_url"] = cover(888_001);
    base["barcode"] = json!("75960607910000111");
    let mut variant = issue_row(&series, 1001, "1", "2013-03-00");
    variant["variant_of"] = json!(1000);
    variant["descriptor"] = json!("1 [Jock Cover]");
    variant["variant_name"] = json!("Jock Cover");
    variant["barcode"] = json!("75960607910000121");
    variant["cover_url"] = cover(888_002);
    let mut second = issue_row(&series, 1002, "2", "2013-04-00");
    second["cover_url"] = cover(888_003);
    FakeGcd::new().with_rows(series, vec![base, variant, second])
}

async fn fake_client(fake: FakeGcd) -> (TestApp, MockServer, GcdClient) {
    let mock = MockServer::start().await;
    fake.mount(&mock).await;
    let app = TestApp::spawn().await;
    let c = client(&app, &mock);
    (app, mock, c)
}

#[tokio::test]
async fn series_search_asks_for_the_start_year_first() {
    let (_app, mock, c) = fake_client(
        FakeGcd::new()
            .with_series(
                1482,
                "Fantastic Four",
                1961,
                &issues(&[("1", "1961-11-00")]),
                1,
            )
            .with_series(
                11218,
                "Fantastic Four",
                1998,
                &issues(&[("1", "1998-01-00")]),
                50,
            ),
    )
    .await;
    let got = c
        .search_series(&series_query("Fantastic Four", Some(1961)))
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    let f = &got[0];
    assert_eq!((f.source, f.external_id.as_str()), (Source::Gcd, "1482"));
    assert_eq!(f.year, Some(1961));
    assert_eq!(f.publisher.as_deref(), Some("Marvel"));
    assert_eq!(f.issue_count, Some(1));
    assert_eq!(f.format.as_deref(), Some("Ongoing Series"));
    assert_eq!(
        f.external_url.as_deref(),
        Some("https://www.comics.org/series/1482/")
    );
    assert_eq!(v2_requests(&mock).await.len(), 1);

    // An off-by-one local year widens to every year, nearest first.
    let got = c
        .search_series(&series_query("Fantastic Four", Some(1962)))
        .await
        .unwrap();
    let ids: Vec<_> = got.iter().map(|c| c.external_id.as_str()).collect();
    assert_eq!(ids, ["1482", "11218"]);
    let sent = v2_requests(&mock).await.len();
    assert_eq!(sent, 3);
    // Repeating a search is free for a day.
    c.search_series(&series_query("Fantastic Four", Some(1962)))
        .await
        .unwrap();
    assert_eq!(v2_requests(&mock).await.len(), sent);
}

#[tokio::test]
async fn slashed_and_article_titles_find_the_exact_series() {
    let one = issues(&[("1", "2013-08-00")]);
    let (_app, _mock, c) = fake_client(
        FakeGcd::new()
            .with_series(70000, "Batman / Superman", 2013, &one, 1)
            .with_series(70001, "Superman", 2011, &one, 10)
            .with_series(70002, "The Boys", 2006, &one, 20)
            .with_series(70003, "Boys' Ranch", 1950, &one, 30),
    )
    .await;
    for (name, id) in [("Batman/Superman", "70000"), ("The Boys", "70002")] {
        let got = c.search_series(&series_query(name, None)).await.unwrap();
        assert_eq!(got[0].external_id, id, "{name}: {got:?}");
    }
}

#[tokio::test]
async fn series_candidates_get_their_first_issues_cover_once() {
    let (_app, mock, c) = fake_client(avengers()).await;
    let mut got = c
        .search_series(&series_query("New Avengers", Some(2013)))
        .await
        .unwrap();
    assert_eq!(got[0].cover_image_url, None);
    c.fill_series_covers(&mut got).await;
    let url = got[0].cover_image_url.clone().expect("cover");
    assert!(url.contains("888001.jpg?verify="), "{url}");
    let sent = v2_requests(&mock).await.len();
    got[0].cover_image_url = None;
    c.fill_series_covers(&mut got).await;
    assert_eq!(got[0].cover_image_url, Some(url));
    assert_eq!(v2_requests(&mock).await.len(), sent, "cached");
}

#[tokio::test]
async fn narrowed_issue_search_reads_one_number_with_its_covers() {
    let (_app, mock, c) = fake_client(avengers()).await;
    let got = c
        .search_issue(&issue_query(Some("70463"), "New Avengers", "1"))
        .await
        .unwrap();
    assert_eq!(got.len(), 1, "variants fold into their base");
    let i = &got[0];
    assert_eq!(i.external_id, "1000");
    assert_eq!(i.issue_number.as_deref(), Some("1"));
    assert_eq!(i.cover_date, chrono::NaiveDate::from_ymd_opt(2013, 3, 1));
    assert_eq!(i.series_name.as_deref(), Some("New Avengers"));
    assert_eq!(i.series_year, Some(2013));
    assert_eq!(i.series_external_id.as_deref(), Some("70463"));
    assert!(i.cover_image_url.as_deref().unwrap().contains("888001"));
    assert_eq!(i.alternate_cover_urls.len(), 1);
    assert!(i.alternate_cover_urls[0].contains("888002"));
    // The number + the series summary.
    assert_eq!(v2_requests(&mock).await.len(), 2);
}

/// GCD's `number` filter is exact, and its numbers aren't always the
/// canonical ones: the listing supplies the stored spelling.
#[tokio::test]
async fn narrowed_issue_search_finds_gcd_spellings_of_a_number() {
    let (_app, mock, c) = fake_client(FakeGcd::new().with_series(
        11218,
        "Fantastic Four",
        1998,
        &issues(&[
            ("41", "2001-05-00"),
            ("42 (471)", "2001-06-00"),
            ("[163]", "2002-01-00"),
        ]),
        400,
    ))
    .await;
    for (n, id) in [("42", "401"), ("163", "402")] {
        let got = c
            .search_issue(&issue_query(Some("11218"), "Fantastic Four", n))
            .await
            .unwrap();
        assert_eq!(got.len(), 1, "#{n}");
        assert_eq!(got[0].external_id, id);
        assert_eq!(got[0].issue_number.as_deref(), Some(n));
    }
    // With the listing cached, a number the series lacks asks nothing.
    let sent = v2_requests(&mock).await.len();
    let none = c
        .search_issue(&issue_query(Some("11218"), "Fantastic Four", "999"))
        .await
        .unwrap();
    assert!(none.is_empty());
    assert_eq!(v2_requests(&mock).await.len(), sent);
}

/// The compare screen and the cover match had no GCD covers for a series
/// that wasn't matched yet: the broad search only read coverless rows.
#[tokio::test]
async fn broad_issue_search_brings_covers_and_skips_ended_series() {
    let old = issues(&[("1", "2005-01-00")]);
    let mut ended = series_row(14000, "New Avengers", 2005, 1);
    ended["year_ended"] = json!(2010);
    let rows = vec![issue_row(&ended, 900, "1", &old[0].1)];
    let (_app, mock, c) = fake_client(avengers().with_rows(ended, rows)).await;
    let mut q = issue_query(None, "New Avengers", "1");
    q.cover_year = Some(2013);
    let got = c.search_issue(&q).await.unwrap();
    assert_eq!(got.len(), 1, "{got:?}");
    assert_eq!(got[0].external_id, "1000");
    assert!(got[0].cover_image_url.is_some());
    assert_eq!(got[0].alternate_cover_urls.len(), 1);
    // One search, one number lookup.
    assert_eq!(v2_requests(&mock).await.len(), 2);
}

/// No exactly-named v2 series has the number: v1 still looks across every
/// series whose name contains the term, and the hit's cover comes from v2.
#[tokio::test]
async fn broad_issue_search_falls_back_to_v1() {
    let mock = MockServer::start().await;
    avengers().mount(&mock).await;
    Mock::given(method("GET"))
        .and(path("/api/series/name/Avengers/issue/2/"))
        .and(query_param("format", "json"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "count": 1, "next": null, "previous": null,
            "results": [{
                "api_url": "https://www.comics.org/api/issue/1002/?format=json",
                "series_name": "New Avengers (2013 series)",
                "descriptor": "2",
                "publication_date": "April 2013",
                "variant_of": null,
                "series": "https://www.comics.org/api/series/70463/?format=json"
            }]
        })))
        .expect(1)
        .mount(&mock)
        .await;
    let app = TestApp::spawn().await;
    let got = client(&app, &mock)
        .search_issue(&issue_query(None, "Avengers", "2"))
        .await
        .unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].external_id, "1002");
    assert!(
        got[0]
            .cover_image_url
            .as_deref()
            .unwrap()
            .contains("888003")
    );
}

#[tokio::test]
async fn barcode_finds_the_issue_whatever_the_series_is_called() {
    let (_app, mock, c) = fake_client(avengers()).await;
    let mut q = issue_query(None, "Avengers, The New", "1");
    // The variant's barcode: the base issue is what Folio links.
    q.barcodes = vec!["75960607910000121".into()];
    let got = c.search_issue(&q).await.unwrap();
    assert_eq!(got.len(), 1);
    assert_eq!(got[0].external_id, "1000");
    assert_eq!(got[0].series_external_id.as_deref(), Some("70463"));
    assert!(
        !v2_requests(&mock)
            .await
            .iter()
            .any(|r| r.contains("search="))
    );
    // A barcode filed under another number is a mis-tagged file.
    q.issue_number = "2".into();
    assert!(c.search_issue(&q).await.unwrap().is_empty());
}

// ────────────────────── listings ──────────────────────

#[tokio::test]
async fn series_listing_pages_dates_and_caches() {
    let many: Vec<(String, String)> = (1..=416)
        .map(|n: u32| {
            let m = 10 + n;
            (
                n.to_string(),
                format!("{}-{:02}-00", 1961 + m / 12, m % 12 + 1),
            )
        })
        .collect();
    let (_app, mock, c) =
        fake_client(FakeGcd::new().with_series(1482, "Fantastic Four", 1961, &many, 1)).await;
    let list = c
        .list_series_issues("1482", &IssueListOpts::default())
        .await
        .unwrap();
    assert_eq!(list.series_name.as_deref(), Some("Fantastic Four"));
    assert_eq!(list.issues.len(), 416);
    assert!(list.complete);
    assert_eq!(
        list.issues[0].cover_date,
        chrono::NaiveDate::from_ymd_opt(1961, 12, 1)
    );
    assert!(list.issues.iter().all(|i| i.cover_date.is_some()));
    // ⌈416/200⌉ pages + the series summary.
    assert_eq!(list.requests, 4);
    let again = c
        .list_series_issues("1482", &IssueListOpts::default())
        .await
        .unwrap();
    assert_eq!(again.requests, 0);
    let numbers = c.list_series_issue_numbers("1482").await.unwrap();
    assert_eq!(numbers.len(), 416);
    assert_eq!(v2_requests(&mock).await.len(), 4);

    // A page cap is an incomplete listing, not a short series.
    let capped = c
        .list_series_issues("1482", &IssueListOpts { max_pages: 1 })
        .await
        .unwrap();
    assert!(!capped.complete);
    assert_eq!(capped.issues.len(), 200);
}

// ────────────────────── details ──────────────────────

/// Serve one record with an `ETag`, counting full and conditional reads.
#[tokio::test]
async fn unchanged_details_revalidate_until_the_full_refetch() {
    let mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/70463/"))
        .and(header_exists("if-none-match"))
        .respond_with(ResponseTemplate::new(304))
        .expect(1)
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/70463/"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("ETag", "\"abc\"")
                .set_body_json(series_row(70463, "New Avengers", 2013, 2)),
        )
        .expect(2)
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series-bonds/"))
        .respond_with(ResponseTemplate::new(200).set_body_json(empty_page()))
        .mount(&mock)
        .await;
    let app = TestApp::spawn().await;
    let c = client(&app, &mock);
    let fetch = async |v: Option<&Validators>| c.fetch_series_conditional("70463", v).await;
    let ConditionalFetch::Fresh { validators, .. } = fetch(None).await.unwrap() else {
        panic!("first fetch is whole");
    };
    assert_eq!(validators.etag.as_deref(), Some("\"abc\""));
    assert!(matches!(
        fetch(Some(&validators)).await.unwrap(),
        ConditionalFetch::NotModified
    ));
    // The record's ETag misses edits to its stories and bonds, so after a
    // month the validators are ignored and it is read whole again.
    let mut redis = app.state().jobs.redis.clone();
    let gone: i64 = redis::cmd("DEL")
        .arg("metadata:gcd:v2:full:series:70463")
        .query_async(&mut redis)
        .await
        .unwrap();
    assert_eq!(gone, 1);
    assert!(matches!(
        fetch(Some(&validators)).await.unwrap(),
        ConditionalFetch::Fresh { .. }
    ));
}

/// With the budget nearly spent an issue still applies, but nothing says
/// it is up to date: the next refresh completes it.
#[tokio::test]
async fn low_budget_skips_extras_and_stays_refreshable() {
    let (app, mock, c) = fake_client(avengers()).await;
    let mut redis = app.state().jobs.redis.clone();
    let spend = rate_limit::GCD_HOUR.capacity - server::metadata::gcd::EXTRAS_BUDGET_FLOOR + 1;
    for _ in 0..spend {
        rate_limit::reserve(&mut redis, &rate_limit::GCD_HOUR)
            .await
            .unwrap();
    }
    let ConditionalFetch::Fresh {
        payload,
        validators,
    } = c.fetch_issue_conditional("1000", None).await.unwrap()
    else {
        panic!("fresh");
    };
    assert_eq!(payload.issue_number.as_deref(), Some("1"));
    assert!(payload.variants.is_empty());
    assert!(validators.is_empty());
    let asked = v2_requests(&mock).await;
    assert!(!asked.iter().any(|r| r.contains("number=")), "{asked:?}");
}

#[tokio::test]
async fn fetch_issue_maps_identifiers_story_data_and_variant_artist() {
    let mock = MockServer::start().await;
    mount_recorded(&mock).await;
    let app = TestApp::spawn().await;
    let m = client(&app, &mock)
        .fetch_issue("276819")
        .await
        .expect("fetch_issue");
    assert_eq!(m.series_name.as_deref(), Some("Invincible"));
    assert_eq!(m.publisher.as_deref(), Some("Image"));
    assert_eq!(
        m.imprint, None,
        "\"Image\" emblem under Image is no imprint"
    );
    assert_eq!(m.series_type.as_deref(), Some("Ongoing Series"));
    assert_eq!(m.format, None);
    assert_eq!(m.volume, Some(1));
    // Cover month from "January 2003"; the key date is the on-sale day.
    assert_eq!(m.cover_date, chrono::NaiveDate::from_ymd_opt(2003, 1, 1));
    assert_eq!(m.store_date, chrono::NaiveDate::from_ymd_opt(2003, 1, 22));
    assert_eq!(m.price, Some(2.95));
    assert_eq!(m.page_count, Some(36));
    assert_eq!(m.genres, vec!["Superhero"]);
    assert_eq!(m.age_rating, None);
    let upc = m
        .identifiers
        .iter()
        .find(|i| i.source == Source::Upc)
        .expect("barcode → upc");
    assert_eq!(upc.id, "70985310507700111");
    let has = |n: &str, r: &str| m.credits.iter().any(|c| c.name == n && c.role == r);
    assert!(has("Robert Kirkman", "Writer"));
    assert!(has("Cory Walker", "Penciller"));
    assert!(has("Cory Walker", "CoverArtist"), "signed-as stripped");
    assert!(has("Bill Crabtree", "Colorist"));
    assert!(
        !m.credits.iter().any(|c| c.name == "Jim Valentino"),
        "publisher is production staff, not an editor"
    );
    let first: Vec<_> = m
        .characters
        .iter()
        .filter(|c| c.is_first_appearance)
        .map(|c| c.name.as_str())
        .collect();
    assert!(first.contains(&"Titan"), "{first:?}");
    assert!(!first.contains(&"Invincible"));
    assert!(m.characters.iter().any(|c| c.name == "Omni-Man"));
    // Variant: label + artist parsed from `variant_name`.
    let v = m
        .variants
        .iter()
        .find(|v| v.artist_name.is_some())
        .expect("artist-tagged variant");
    assert_eq!(v.artist_name.as_deref(), Some("Cory Walker"));
    assert!(
        v.label
            .as_deref()
            .unwrap()
            .starts_with("2015 SDCC Exclusive")
    );
    assert!(v.image_url.as_deref().unwrap().contains("1642931"));
    assert_eq!(v.identifiers[0].source, Source::Gcd);
    assert_eq!(v.identifiers[0].id, "1891379");
}

#[tokio::test]
async fn fetch_issue_maps_detail_and_caches_series_summary() {
    let mock = MockServer::start().await;
    mount_recorded(&mock).await;
    let app = TestApp::spawn().await;
    let c = client(&app, &mock);
    let m = c.fetch_issue("16556").await.expect("fetch_issue");
    assert_eq!(m.series_name.as_deref(), Some("Fantastic Four"));
    assert_eq!(m.series_external_id.as_deref(), Some("1482"));
    assert_eq!(m.year_began, Some(1961));
    assert_eq!(m.publisher.as_deref(), Some("Marvel"));
    assert_eq!(m.language_code.as_deref(), Some("en"));
    assert_eq!(m.issue_number.as_deref(), Some("1"));
    assert_eq!(m.title.as_deref(), Some("The Fantastic Four!"));
    assert_eq!(m.cover_date, chrono::NaiveDate::from_ymd_opt(1961, 11, 1));
    assert_eq!(m.store_date, chrono::NaiveDate::from_ymd_opt(1961, 8, 8));
    assert_eq!(m.page_count, Some(36));
    assert_eq!(m.price, Some(0.10));
    let has = |n: &str, r: &str| m.credits.iter().any(|c| c.name == n && c.role == r);
    assert!(has("Stan Lee", "Writer"));
    assert!(has("Stan Lee", "Editor"));
    assert!(has("Jack Kirby", "Penciller"));
    assert!(has("Jack Kirby", "CoverArtist"));
    assert!(has("Artie Simek", "Letterer"));
    assert!(has("Stan Goldberg", "Colorist"));
    assert!(
        m.teams.iter().any(|t| t.name == "Fantastic Four"),
        "teams: {:?}",
        m.teams
    );
    let mole = m
        .characters
        .iter()
        .find(|c| c.name == "Mole Man")
        .expect("Mole Man");
    assert!(mole.is_first_appearance);
    assert!(m.description.as_deref().unwrap().contains("rocket trip"));
    assert_eq!(m.identifiers[0].source, Source::Gcd);
    assert_eq!(m.identifiers[0].id, "16556");
    assert_eq!(m.series_type.as_deref(), Some("Ongoing Series"));
    assert_eq!(m.imprint, None, "brand emblem \"MC\" is not an imprint");
    // The British price variant (variant_of → 16556) became a gallery row.
    assert_eq!(m.variants.len(), 1, "{:?}", m.variants);
    assert_eq!(m.variants[0].label.as_deref(), Some("British"));
    assert_eq!(m.variants[0].artist_name, None);
    assert!(
        m.variants[0]
            .image_url
            .as_deref()
            .unwrap()
            .contains("1157906")
    );

    // GCD ids for the creators the credits name.
    let lee = m.credits.iter().find(|c| c.name == "Stan Lee").unwrap();
    assert!(
        lee.identifiers.iter().any(|i| i.source == Source::Gcd),
        "{lee:?}"
    );

    // Second fetch: the variants and the series summary come from Redis.
    let count = |r: &[String], p: &str| r.iter().filter(|x| x.contains(p)).count();
    c.fetch_issue("16556").await.expect("second fetch");
    let asked = v2_requests(&mock).await;
    assert_eq!(count(&asked, "issues/16556/"), 2);
    assert_eq!(count(&asked, "number=1"), 1);
    assert_eq!(count(&asked, "series/1482/"), 1, "{asked:?}");
}

#[tokio::test]
async fn fetch_series_maps_detail_with_publisher_name() {
    let mock = MockServer::start().await;
    mount_recorded(&mock).await;
    let app = TestApp::spawn().await;
    let m = client(&app, &mock)
        .fetch_series("63051")
        .await
        .expect("fetch_series");
    assert_eq!(m.series_name.as_deref(), Some("Saga"));
    assert_eq!(m.year_began, Some(2012));
    assert_eq!(m.year_end, None);
    assert_eq!(m.publisher.as_deref(), Some("Image"));
    assert_eq!(m.series_type.as_deref(), Some("Ongoing Series"));
    assert_eq!(m.format, None, "ongoing → no Format churn");
    assert_eq!(m.language_code.as_deref(), Some("en"));
    assert_eq!(m.source_provider, Some(Source::Gcd));
    assert_eq!(
        m.source_url.as_deref(),
        Some("https://www.comics.org/series/63051/")
    );
}

#[tokio::test]
async fn gcd_cover_challenge_fails_fast_and_once() {
    server::metadata::cover_block::clear();
    let mock = MockServer::start().await;
    let app = TestApp::spawn().await;
    let c = client(&app, &mock);
    // The shared fetch path refuses non-https + private hosts, so a
    // wiremock CDN can't stand in for files1; exercise the detection
    // predicate, then the memo-driven client path.
    let mut headers = reqwest::header::HeaderMap::new();
    headers.insert("cf-mitigated", "challenge".parse().unwrap());
    assert!(server::util::ssrf::is_bot_challenge(
        reqwest::StatusCode::FORBIDDEN,
        &headers
    ));
    assert!(!server::util::ssrf::is_bot_challenge(
        reqwest::StatusCode::FORBIDDEN,
        &reqwest::header::HeaderMap::new()
    ));
    server::metadata::cover_block::note_blocked("https://files1.comics.org/a.jpg");
    let started = std::time::Instant::now();
    match c
        .fetch_cover("https://files1.comics.org//img/gcd/covers_by_id/258/w400/258242.jpg")
        .await
    {
        Err(ProviderError::CoverUnavailable(msg)) => {
            assert!(msg.contains("files1.comics.org"), "{msg}");
        }
        other => panic!("expected CoverUnavailable, got {other:?}"),
    }
    assert!(
        started.elapsed() < std::time::Duration::from_millis(200),
        "blocked host must short-circuit without a request"
    );
    assert!(!ProviderError::CoverUnavailable("x".into()).is_transient());
}

#[tokio::test]
async fn auth_quota_and_schema_errors_classify() {
    let mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/1/"))
        .respond_with(
            ResponseTemplate::new(401)
                .set_body_json(json!({"detail": "Invalid username/password."})),
        )
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/2/"))
        .respond_with(
            ResponseTemplate::new(429)
                .insert_header("Retry-After", "120")
                .set_body_json(
                    json!({"detail": "Request was throttled. Expected available in 120 seconds."}),
                ),
        )
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/3/"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>maintenance</html>"))
        .mount(&mock)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/4/"))
        .respond_with(ResponseTemplate::new(404).set_body_json(json!({"detail": "Not found."})))
        .mount(&mock)
        .await;
    let app = TestApp::spawn().await;
    let c = client(&app, &mock);
    assert!(matches!(
        c.fetch_series("1").await,
        Err(ProviderError::Unauthorized(_))
    ));
    assert!(matches!(
        c.fetch_series("3").await,
        Err(ProviderError::InvalidResponse(_))
    ));
    assert!(matches!(
        c.fetch_series("4").await,
        Err(ProviderError::NotFound(_))
    ));
    // Last error surfaced for the admin card.
    let last = server::metadata::budget::load_last_error(&app.state().jobs.redis, Source::Gcd)
        .await
        .expect("last error recorded");
    assert!(last.message.contains("not found"), "{}", last.message);
    // The 429 goes last: GCD's own `Retry-After` drains the local hour
    // bucket, so the next call is denied here without an HTTP request.
    match c.fetch_series("2").await {
        Err(ProviderError::QuotaExceeded { retry_after_secs }) => assert_eq!(retry_after_secs, 120),
        other => panic!("expected QuotaExceeded, got {other:?}"),
    }
    let before = mock.received_requests().await.unwrap().len();
    match c.fetch_series("3").await {
        Err(ProviderError::QuotaExceeded { retry_after_secs }) => {
            assert!(
                (100..=120).contains(&retry_after_secs),
                "{retry_after_secs}"
            );
        }
        other => panic!("expected local quota denial after upstream 429, got {other:?}"),
    }
    assert_eq!(mock.received_requests().await.unwrap().len(), before);
}

// ────────────────────── round trips ──────────────────────

fn apply_args(run_id: Uuid, ordinal: i32) -> ApplyArgs {
    ApplyArgs {
        run_id,
        ordinal,
        mode: ApplyMode::FillMissing,
        apply_cover: false,
        cover_overwrite_policy: CoverOverwritePolicy::WhenMissing,
        override_user_edits: false,
        actor_id: None,
        selected_fields: None,
        override_external_id_sources: std::collections::HashSet::new(),
    }
}

async fn spawn_gcd_app(mock: &MockServer) -> TestApp {
    TestApp::spawn_with_gcd("gcd-user", "gcd-pass", true, Some(mock.uri())).await
}

/// A finished series search for `series_id`; the exact match is ordinal 0.
async fn search_series_run(
    app: &TestApp,
    lib_id: Uuid,
    series_id: Uuid,
    name: &str,
    year: i32,
) -> Uuid {
    let state = app.state();
    let providers = orchestrator::build_providers(&state.cfg(), state.jobs.redis.clone());
    let facts = SeriesQueryFacts {
        name: name.into(),
        year: Some(year),
        publisher: None,
        volume: None,
        format: None,
    };
    let run_id = orchestrator::start_run(
        &state.db,
        StartRunArgs {
            scope: orchestrator::scope::SERIES,
            scope_entity_id: Some(series_id.to_string()),
            library_id: Some(lib_id),
            triggered_by: None,
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &[Source::Gcd],
            query: StoredQuery::Series(facts.clone()),
            batch_id: None,
        },
    )
    .await
    .unwrap();
    orchestrator::run_series_search(
        &state.db,
        run_id,
        &providers,
        &facts,
        Thresholds::new(80.0, 60.0),
        &PreFilter::default(),
        3,
        None,
    )
    .await
    .expect("series search");
    run_id
}

#[tokio::test]
async fn series_search_then_apply_round_trips_through_the_factory() {
    let mock = MockServer::start().await;
    mount_recorded(&mock).await;
    let app = spawn_gcd_app(&mock).await;
    let state = app.state();

    let providers = orchestrator::build_providers(&state.cfg(), state.jobs.redis.clone());
    assert_eq!(providers.len(), 1);
    assert_eq!(providers[0].id(), Source::Gcd);

    let dir = tempdir().unwrap();
    let lib_id = LibrarySeed::new(dir.path()).insert(&state.db).await;
    let series_id = SeriesSeed::new(lib_id, "Saga").insert(&state.db).await;
    {
        let row = entity::series::Entity::find_by_id(series_id)
            .one(&state.db)
            .await
            .unwrap()
            .unwrap();
        let mut am: entity::series::ActiveModel = row.into();
        am.year = Set(None);
        am.publisher = Set(None);
        am.update(&state.db).await.unwrap();
    }

    let run_id = search_series_run(&app, lib_id, series_id, "Saga", 2012).await;
    let rows = orchestrator::fetch_candidates(&state.db, run_id)
        .await
        .unwrap();
    // Exact-name Saga runs rank above "Batman Saga" & co.
    let top = &rows[0];
    assert_eq!(top.source, "gcd");
    let saga = rows
        .iter()
        .find(|r| r.external_id == "63051")
        .expect("Image Saga candidate persisted");

    let outcome = apply_series_inline(&state, series_id, apply_args(run_id, saga.ordinal))
        .await
        .expect("apply GCD series");
    assert!(
        outcome.applied_fields.contains(&"year_began".to_owned()),
        "{:?}",
        outcome.applied_fields
    );
    let after = entity::series::Entity::find_by_id(series_id)
        .one(&state.db)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(after.year, Some(2012));
    assert_eq!(after.publisher.as_deref(), Some("Image"));
    let ext = entity::external_id::Entity::find()
        .filter(entity::external_id::Column::EntityType.eq("series"))
        .filter(entity::external_id::Column::EntityId.eq(series_id.to_string()))
        .filter(entity::external_id::Column::Source.eq("gcd"))
        .one(&state.db)
        .await
        .unwrap()
        .expect("gcd external id written");
    assert_eq!(ext.external_id, "63051");
}

#[tokio::test]
async fn issue_search_then_apply_round_trips_through_the_factory() {
    // The apply now collects the British variant; its cover lives on
    // GCD's challenged CDN — mark it blocked so no test touches the
    // network (the production memo does the same after one 403).
    for url in [
        "https://files1.comics.org/a.jpg",
        &format!(
            "https://files1.comics.org/a.jpg?verify={}-a",
            chrono::Utc::now().timestamp()
        ),
    ] {
        server::metadata::cover_block::note_blocked(url);
    }
    let mock = MockServer::start().await;
    mount_recorded(&mock).await;
    let app = spawn_gcd_app(&mock).await;
    let state = app.state();

    let dir = tempdir().unwrap();
    let lib_id = LibrarySeed::new(dir.path()).insert(&state.db).await;
    let series_id = SeriesSeed::new(lib_id, "Fantastic Four")
        .insert(&state.db)
        .await;
    let cbz = dir.path().join("ff-001.cbz");
    let issue_id = IssueSeed::new(lib_id, series_id, &cbz, b"dummy", 1.0)
        .insert(&state.db)
        .await;

    let facts = IssueQueryFacts {
        special_type: None,
        archive_series_name: None,
        series_name: "Fantastic Four".into(),
        series_year: Some(1961),
        publisher: None,
        volume: None,
        issue_number: "1".into(),
        issue_year: Some(1961),
        format: None,
        barcodes: Vec::new(),
    };
    let providers = orchestrator::build_providers(&state.cfg(), state.jobs.redis.clone());
    let run_id = orchestrator::start_run(
        &state.db,
        StartRunArgs {
            scope: orchestrator::scope::ISSUE,
            scope_entity_id: Some(issue_id.clone()),
            library_id: Some(lib_id),
            triggered_by: None,
            trigger_kind: orchestrator::trigger_kind::MANUAL,
            providers: &[Source::Gcd],
            query: StoredQuery::Issue(facts.clone()),
            batch_id: None,
        },
    )
    .await
    .unwrap();
    let ranked = orchestrator::run_issue_search(
        &state.db,
        run_id,
        &providers,
        &facts,
        &[],
        Thresholds::new(80.0, 60.0),
        3,
        None,
    )
    .await
    .expect("issue search");
    assert_eq!(ranked.len(), 1);
    assert_eq!(ranked[0].external_id, "16556");

    // "Apply cover" against GCD's challenged CDN degrades to a clean skip.
    let mut args = apply_args(run_id, 0);
    args.apply_cover = true;
    let outcome = apply_issue_inline(&state, &issue_id, args)
        .await
        .expect("apply GCD issue");
    // The applied issue record names its series: the local series had no
    // GCD id, so it takes that one — a series-level id at no request.
    let series_gcd = entity::external_id::Entity::find()
        .filter(entity::external_id::Column::EntityType.eq("series"))
        .filter(entity::external_id::Column::EntityId.eq(series_id.to_string()))
        .filter(entity::external_id::Column::Source.eq("gcd"))
        .one(&state.db)
        .await
        .unwrap()
        .expect("series GCD id promoted from the applied issue");
    assert!(!series_gcd.external_id.is_empty());
    assert_eq!(series_gcd.set_by, "gcd");
    assert!(!outcome.cover_replaced);
    assert!(
        outcome
            .cover_skipped_reason
            .as_deref()
            .is_some_and(|r| r.starts_with("cover_unavailable:")),
        "{:?}",
        outcome.cover_skipped_reason
    );
    assert!(
        outcome.applied_fields.contains(&"credits".to_owned()),
        "{:?}",
        outcome.applied_fields
    );
    // Credits landed in the junction with the canonical (lowercase,
    // WP-8.1) roles GCD's free-text story credits were mapped onto.
    let credits = entity::issue_credit::Entity::find()
        .filter(entity::issue_credit::Column::IssueId.eq(issue_id.clone()))
        .all(&state.db)
        .await
        .unwrap();
    let roles: std::collections::HashSet<_> = credits.iter().map(|c| c.role.as_str()).collect();
    for role in [
        "writer",
        "penciller",
        "inker",
        "colorist",
        "letterer",
        "editor",
        "cover_artist",
    ] {
        assert!(roles.contains(role), "missing {role}: {roles:?}");
    }
    // …so the per-role CSV read-cache was rebuilt (WP-8.1 regression:
    // `Writer` rows left `issues.writer` empty).
    let row = entity::issue::Entity::find_by_id(issue_id.clone())
        .one(&state.db)
        .await
        .unwrap()
        .unwrap();
    assert!(
        row.writer.as_deref().is_some_and(|w| !w.is_empty()),
        "{:?}",
        row.writer
    );
    assert!(row.cover_artist.as_deref().is_some_and(|w| !w.is_empty()));
    let ext = entity::external_id::Entity::find()
        .filter(entity::external_id::Column::EntityType.eq("issue"))
        .filter(entity::external_id::Column::EntityId.eq(issue_id.clone()))
        .filter(entity::external_id::Column::Source.eq("gcd"))
        .one(&state.db)
        .await
        .unwrap()
        .expect("gcd issue id written");
    assert_eq!(ext.external_id, "16556");
}

// ────────────────────── admin surface ──────────────────────

async fn register_admin(app: &TestApp) -> String {
    let resp = app
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/local/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(
                    r#"{"email":"admin@example.com","password":"correctly-horse-battery"}"#,
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
    resp.headers()
        .get_all(header::SET_COOKIE)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .filter_map(|c| c.split(';').next())
        .filter(|c| c.starts_with("__Host-comic_session=") || c.starts_with("__Host-comic_csrf="))
        .collect::<Vec<_>>()
        .join("; ")
}

fn csrf_of(cookie: &str) -> String {
    cookie
        .split("; ")
        .find_map(|c| c.strip_prefix("__Host-comic_csrf="))
        .unwrap()
        .to_owned()
}

async fn call(app: &TestApp, cookie: &str, m: Method, uri: &str) -> (StatusCode, Value) {
    let resp = app
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method(m)
                .uri(uri)
                .header(header::COOKIE, cookie)
                .header("X-CSRF-Token", csrf_of(cookie))
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

#[tokio::test]
async fn admin_providers_list_shows_gcd_budget_bar() {
    let mock = MockServer::start().await;
    let app = spawn_gcd_app(&mock).await;
    let cookie = register_admin(&app).await;
    let (status, body) = call(&app, &cookie, Method::GET, "/api/admin/metadata/providers").await;
    assert_eq!(status, StatusCode::OK);
    let gcd = body["providers"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["id"] == "gcd")
        .expect("gcd row")
        .clone();
    assert_eq!(gcd["label"], "Grand Comics Database");
    assert_eq!(gcd["configured"], true);
    assert_eq!(gcd["enabled"], true);
    assert_eq!(gcd["quota"]["remaining_hour"], 200);
    assert_eq!(gcd["quota"]["remaining_day"], 2000);
    assert_eq!(gcd["budget"]["limit"], 2000);
    assert_eq!(gcd["budget"]["window"], "day");
}

#[tokio::test]
async fn admin_test_endpoint_exercises_gcd_health_check() {
    let mock = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/api/v2/series/"))
        .and(query_param("name", "__folio_health_check__"))
        .and(basic_auth("gcd-user", "gcd-pass"))
        .respond_with(ResponseTemplate::new(200).set_body_json(empty_page()))
        .expect(1)
        .mount(&mock)
        .await;
    let app = spawn_gcd_app(&mock).await;
    let cookie = register_admin(&app).await;
    let (status, body) = call(
        &app,
        &cookie,
        Method::POST,
        "/api/admin/metadata/providers/gcd/test",
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{body}");
    assert_eq!(body["ok"], true);
    let audit = entity::audit_log::Entity::find()
        .filter(entity::audit_log::Column::Action.eq("admin.metadata.providers.test"))
        .filter(entity::audit_log::Column::TargetId.eq("gcd"))
        .one(&app.state().db)
        .await
        .unwrap();
    assert!(audit.is_some(), "test call is audit-logged");
}

#[tokio::test]
async fn admin_test_endpoint_400s_without_gcd_credentials() {
    let app = TestApp::spawn().await;
    let cookie = register_admin(&app).await;
    let (status, body) = call(
        &app,
        &cookie,
        Method::POST,
        "/api/admin/metadata/providers/gcd/test",
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"]["code"], "metadata.no_credentials");
}

/// A series bond says which series continues which: it is stored as that
/// kind for a series that isn't here, and suggested as that kind for one
/// that is.
#[tokio::test]
async fn series_bonds_become_continues_links_and_suggestions() {
    let one = issues(&[("1", "1992-08-00")]);
    let mock = MockServer::start().await;
    FakeGcd::new()
        .with_series(4613, "WildC.A.T.s: Covert Action Teams", 1992, &one, 1)
        .with_series(7124, "WildC.A.T.s", 1995, &one, 10)
        .with_series(8000, "Wildcats", 1999, &one, 20)
        .with_bond(4613, 7124, "major_name_numbering_continues")
        .with_bond(7124, 8000, "subnumbering_continues")
        .mount(&mock)
        .await;
    let app = spawn_gcd_app(&mock).await;
    let state = app.state();
    let dir = tempdir().unwrap();
    let lib = LibrarySeed::new(dir.path()).insert(&state.db).await;
    let first = SeriesSeed::new(lib, "WildC.A.T.s: Covert Action Teams")
        .insert(&state.db)
        .await;
    let second = SeriesSeed::new(lib, "WildC.A.T.s").insert(&state.db).await;
    set_external_id(
        &state.db,
        "series",
        &first.to_string(),
        &Identifier::with_canonical_url(Source::Gcd, "4613", "series"),
        SetBy::Provider(Source::Gcd),
    )
    .await
    .unwrap();

    let ranked = search_series_run(&app, lib, second, "WildC.A.T.s", 1995).await;
    apply_series_inline(&state, second, apply_args(ranked, 0))
        .await
        .expect("apply");

    let rows = series_external_relationship::Entity::find()
        .filter(series_external_relationship::Column::FromSeriesId.eq(second))
        .all(&state.db)
        .await
        .unwrap();
    let mut got: Vec<_> = rows
        .iter()
        .map(|r| {
            assert_eq!(r.evidence["field"], "series_bond");
            (
                r.provider_series_id.as_str(),
                r.kind.as_str(),
                r.promoted_series_id.is_some(),
            )
        })
        .collect();
    got.sort();
    assert_eq!(
        got,
        [("4613", "continues", true), ("8000", "continued_by", false)]
    );

    relationship_suggest::run(&state.db, lib).await.unwrap();
    let s = series_relationship_suggestion::Entity::find()
        .all(&state.db)
        .await
        .unwrap();
    assert_eq!(s.len(), 1, "{s:?}");
    let expected = if s[0].from_series_id == second {
        "continues"
    } else {
        "continued_by"
    };
    assert_eq!(s[0].kind.as_str(), expected);
    let reason = s[0].evidence["sources"][0]["reason"].as_str().unwrap_or("");
    assert!(
        reason.contains("WildC.A.T.s (1995) continues the numbering of")
            || s[0]
                .evidence
                .to_string()
                .contains("continues the numbering of"),
        "{:?}",
        s[0].evidence
    );
}
