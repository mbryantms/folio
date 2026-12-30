//! WP-5.5 — entity landing pages (`/characters`, `/teams`, `/arcs`,
//! `/publishers`) + their OPDS navigation feeds.
//!
//! Fixture: two libraries. Library A is granted to a restricted user with
//! a `Teen` age-rating cap; library B is not granted at all. The
//! character "Batman" appears in 3 visible issues of library A (one via
//! the provider FK, two via the scanner's name-only rows), in 1
//! `Mature 17+` issue of library A (hidden by the cap), and in library B.
//! "Joker" only appears in library B. The first registered account is
//! the admin and sees everything.

mod common;

use axum::{
    body::{Body, to_bytes},
    http::{Method, Request, StatusCode, header},
};
use chrono::Utc;
use common::TestApp;
use common::seed::{SeriesSeed, seed_issue, seed_library};
use entity::{library_user_access, user::Entity as UserEntity};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, Database, DatabaseConnection, EntityTrait,
    QueryFilter, Set, Statement, Unchanged,
};
use tower::ServiceExt;
use uuid::Uuid;

struct Authed {
    session: String,
    csrf: String,
    user_id: Uuid,
}

async fn register(app: &TestApp, email: &str) -> Authed {
    let body = format!(r#"{{"email":"{email}","password":"correctly-horse-battery"}}"#);
    let resp = app
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::POST)
                .uri("/auth/local/register")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(body))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::CREATED);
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
            .and_then(|c| c.split(';').next())
            .map(|kv| kv.split_once('=').map(|(_, v)| v.to_owned()).unwrap())
            .expect("cookie")
    };
    let session = extract("__Host-comic_session=");
    let csrf = extract("__Host-comic_csrf=");
    let db = Database::connect(&app.db_url).await.unwrap();
    let user_row = UserEntity::find()
        .filter(entity::user::Column::Email.eq(email))
        .one(&db)
        .await
        .unwrap()
        .expect("user row");
    Authed {
        session,
        csrf,
        user_id: user_row.id,
    }
}

async fn get(app: &TestApp, uri: &str, user: &Authed) -> (StatusCode, Vec<u8>) {
    let req = Request::builder()
        .method(Method::GET)
        .uri(uri)
        .header(
            header::COOKIE,
            format!(
                "__Host-comic_session={}; __Host-comic_csrf={}",
                user.session, user.csrf
            ),
        )
        .body(Body::empty())
        .unwrap();
    let resp = app.router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec();
    (status, bytes)
}

async fn get_json(app: &TestApp, uri: &str, user: &Authed) -> (StatusCode, serde_json::Value) {
    let (status, bytes) = get(app, uri, user).await;
    let v = if bytes.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)
    };
    (status, v)
}

async fn get_text(app: &TestApp, uri: &str, user: &Authed) -> (StatusCode, String) {
    let (status, bytes) = get(app, uri, user).await;
    (status, String::from_utf8(bytes).unwrap())
}

async fn exec(db: &DatabaseConnection, sql: &str, values: Vec<sea_orm::Value>) {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        values,
    ))
    .await
    .unwrap();
}

async fn add_entity(db: &DatabaseConnection, table: &str, slug: &str, name: &str) -> Uuid {
    let id = Uuid::now_v7();
    exec(
        db,
        &format!("INSERT INTO {table} (id, slug, name, normalized_name) VALUES ($1, $2, $3, $4)"),
        vec![
            id.into(),
            slug.into(),
            name.into(),
            name.trim().to_lowercase().into(),
        ],
    )
    .await;
    id
}

async fn add_character(db: &DatabaseConnection, issue_id: &str, name: &str, fk: Option<Uuid>) {
    exec(
        db,
        "INSERT INTO issue_characters (issue_id, character, character_id) VALUES ($1, $2, $3)",
        vec![issue_id.into(), name.into(), fk.into()],
    )
    .await;
}

async fn set_provenance(db: &DatabaseConnection, issue_id: &str, field: &str, set_by: &str) {
    exec(
        db,
        "INSERT INTO field_provenance (entity_type, entity_id, field, set_by, set_at) \
         VALUES ('issue', $1, $2, $3, now())",
        vec![issue_id.into(), field.into(), set_by.into()],
    )
    .await;
}

/// First column of a one-row query as `i64` (`None` for no row / NULL).
async fn scalar(db: &DatabaseConnection, sql: &str, values: Vec<sea_orm::Value>) -> Option<i64> {
    db.query_one_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        sql,
        values,
    ))
    .await
    .unwrap()
    .and_then(|r| r.try_get::<Option<i64>>("", "n").unwrap())
}

struct Fixture {
    _tmp: tempfile::TempDir,
    db: DatabaseConnection,
    admin: Authed,
    user: Authed,
    lib_a: Uuid,
    series_a: Uuid,
    series_b: Uuid,
    /// Visible, unrated issues of series A, in number order.
    a_issues: Vec<String>,
    /// Series-A issue rated `Mature 17+` (hidden by the Teen cap).
    a_mature: String,
    b_issues: Vec<String>,
}

async fn fixture(app: &TestApp) -> Fixture {
    let admin = register(app, "admin@example.com").await;
    let user = register(app, "reader@example.com").await;
    let db = Database::connect(&app.db_url).await.unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let root_a = tmp.path().join("a");
    let root_b = tmp.path().join("b");
    std::fs::create_dir_all(&root_a).unwrap();
    std::fs::create_dir_all(&root_b).unwrap();
    let lib_a = seed_library(&db, &root_a).await;
    let lib_b = seed_library(&db, &root_b).await;
    let now = Utc::now().fixed_offset();
    library_user_access::ActiveModel {
        library_id: Set(lib_a),
        user_id: Set(user.user_id),
        age_rating_max: Set(Some("Teen".into())),
        hide_unrated: Set(false),
        created_at: Set(now),
        updated_at: Set(now),
    }
    .insert(&db)
    .await
    .unwrap();
    // Make sure the second account is a plain user.
    entity::user::ActiveModel {
        id: Unchanged(user.user_id),
        role: Set(entity::user::UserRole::User),
        ..Default::default()
    }
    .update(&db)
    .await
    .unwrap();

    let series_a = SeriesSeed::new(lib_a, "Detective Comics")
        .with_publisher("DC Comics")
        .insert(&db)
        .await;
    // An admin left series A unrated on purpose (a person-set rating), so
    // the rollups below keep it visible while its Mature issue stays hidden
    // on its own; otherwise the series would take its highest issue rating.
    exec(
        &db,
        "INSERT INTO field_provenance (entity_type, entity_id, field, set_by, set_at) \
         VALUES ('series', $1, 'age_rating', 'user', now())",
        vec![series_a.to_string().into()],
    )
    .await;
    let series_b = SeriesSeed::new(lib_b, "Hidden Tales")
        .with_publisher("Secret Press")
        .insert(&db)
        .await;
    let mut a_issues = Vec::new();
    for n in 1..=4 {
        let p = root_a.join(format!("dc-{n}.cbz"));
        let id = seed_issue(
            &db,
            lib_a,
            series_a,
            &p,
            format!("a{n}").as_bytes(),
            n as f64,
        )
        .await;
        a_issues.push(id);
    }
    let a_mature = a_issues.pop().unwrap();
    exec(
        &db,
        "UPDATE issues SET age_rating = 'Mature 17+' WHERE id = $1",
        vec![a_mature.clone().into()],
    )
    .await;
    let mut b_issues = Vec::new();
    for n in 1..=2 {
        let p = root_b.join(format!("ht-{n}.cbz"));
        let id = seed_issue(
            &db,
            lib_b,
            series_b,
            &p,
            format!("b{n}").as_bytes(),
            n as f64,
        )
        .await;
        b_issues.push(id);
    }
    Fixture {
        _tmp: tmp,
        db,
        admin,
        user,
        lib_a,
        series_a,
        series_b,
        a_issues,
        a_mature,
        b_issues,
    }
}

#[tokio::test]
async fn characters_are_acl_and_cap_filtered_and_paginate() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    let batman = add_entity(&f.db, "character", "batman", "Batman").await;
    add_entity(&f.db, "character", "joker", "Joker").await;
    // One provider-linked row (FK), two scanner name-only rows (one with
    // different casing / whitespace), the capped issue, and library B.
    add_character(&f.db, &f.a_issues[0], "Batman", Some(batman)).await;
    add_character(&f.db, &f.a_issues[1], "batman ", None).await;
    add_character(&f.db, &f.a_issues[2], "Batman", None).await;
    add_character(&f.db, &f.a_mature, "Batman", None).await;
    add_character(&f.db, &f.b_issues[0], "Batman", None).await;
    add_character(&f.db, &f.b_issues[1], "Joker", None).await;

    // ── browse index ──
    let (s, body) = get_json(&app, "/api/characters", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let names: Vec<&str> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["name"].as_str().unwrap())
        .collect();
    assert_eq!(names, vec!["Batman"], "Joker is library-B only");
    assert_eq!(body["total"], 1);
    assert_eq!(
        body["items"][0]["issue_count"], 3,
        "capped + hidden excluded"
    );
    assert_eq!(body["items"][0]["series_count"], 1);

    let (_, body) = get_json(&app, "/api/characters", &f.admin).await;
    assert_eq!(body["total"], 2);
    assert_eq!(body["items"][0]["issue_count"], 5);

    // `q` + `starts_with` filters.
    let (_, body) = get_json(&app, "/api/characters?q=jok", &f.admin).await;
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    let (_, body) = get_json(&app, "/api/characters?starts_with=b", &f.admin).await;
    assert_eq!(body["items"][0]["slug"], "batman");
    let (s, _) = get_json(&app, "/api/characters?starts_with=zz", &f.admin).await;
    assert_eq!(s, StatusCode::UNPROCESSABLE_ENTITY);

    // Index pagination walks without truncation.
    let (_, p1) = get_json(&app, "/api/characters?limit=1", &f.admin).await;
    assert_eq!(p1["items"][0]["name"], "Batman");
    let cursor = p1["next_cursor"].as_str().expect("next page").to_owned();
    let (_, p2) = get_json(
        &app,
        &format!("/api/characters?limit=1&cursor={cursor}"),
        &f.admin,
    )
    .await;
    assert_eq!(p2["items"][0]["name"], "Joker");
    assert!(p2["next_cursor"].is_null());
    assert!(p2.get("total").is_none(), "total only on the first page");

    // ── detail ──
    let (s, body) = get_json(&app, "/api/characters/batman", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(body["kind"], "characters");
    assert_eq!(body["issue_count"], 3);
    assert_eq!(body["series_count"], 1);
    let (s, body) = get_json(&app, "/api/characters/joker", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "hidden-only entity must 404");
    assert_eq!(body["error"]["code"], "not_found");
    let (s, _) = get_json(&app, "/api/characters/joker", &f.admin).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = get_json(&app, "/api/characters/nobody", &f.admin).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    // ── issues: cursor pagination, never leaks hidden/capped rows ──
    let (s, p1) = get_json(&app, "/api/characters/batman/issues?limit=2", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{p1}");
    assert_eq!(p1["total"], 3);
    let mut seen: Vec<String> = p1["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(seen.len(), 2);
    assert_eq!(p1["items"][0]["series_name"], "Detective Comics");
    let cursor = p1["next_cursor"].as_str().expect("second page").to_owned();
    let (_, p2) = get_json(
        &app,
        &format!("/api/characters/batman/issues?limit=2&cursor={cursor}"),
        &f.user,
    )
    .await;
    assert!(p2.get("total").is_none());
    assert!(p2["next_cursor"].is_null());
    seen.extend(
        p2["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["id"].as_str().unwrap().to_owned()),
    );
    assert_eq!(seen, f.a_issues, "number order, no capped/hidden issues");

    let (s, _) = get_json(&app, "/api/characters/batman/issues?cursor=bogus", &f.user).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);

    // Admin sees all five issues across both libraries.
    let (_, all) = get_json(&app, "/api/characters/batman/issues", &f.admin).await;
    assert_eq!(all["total"], 5);
    assert_eq!(all["items"].as_array().unwrap().len(), 5);

    // ── series ──
    let (_, body) = get_json(&app, "/api/characters/batman/series", &f.user).await;
    let ids: Vec<&str> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|s| s["id"].as_str().unwrap())
        .collect();
    assert_eq!(ids, vec![f.series_a.to_string().as_str()]);
    assert_eq!(body["total"], 1);
    let (_, body) = get_json(&app, "/api/characters/batman/series", &f.admin).await;
    assert_eq!(body["total"], 2);
    let _ = f.series_b;
    let _ = f.lib_a;
}

#[tokio::test]
async fn teams_include_series_level_membership() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    add_entity(&f.db, "team", "justice-league", "Justice League").await;
    exec(
        &f.db,
        "INSERT INTO series_teams (series_id, team) VALUES ($1, 'Justice League')",
        vec![f.series_a.into()],
    )
    .await;
    let (s, body) = get_json(&app, "/api/teams/justice-league", &f.admin).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["series_count"], 1);
    assert_eq!(body["issue_count"], 0);
    let (_, body) = get_json(&app, "/api/teams/justice-league/series", &f.admin).await;
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    let (_, body) = get_json(&app, "/api/teams", &f.admin).await;
    assert_eq!(body["items"][0]["slug"], "justice-league");

    // The `Teen`-capped reader: `series_teams` is a rollup of every issue
    // in the series, so a row no visible issue carries does not count.
    let (s, _) = get_json(&app, "/api/teams/justice-league", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, body) = get_json(&app, "/api/teams", &f.user).await;
    assert_eq!(body["items"], serde_json::json!([]), "{body}");
}

#[tokio::test]
async fn locations_match_fk_and_name_rows_and_search() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    let gotham = add_entity(&f.db, "location", "gotham-city", "Gotham City").await;
    add_entity(&f.db, "location", "metropolis", "Metropolis").await;
    // One provider-linked row (FK), one scanner name-only row, the capped
    // issue, and a series-level setting row.
    for (issue, fk) in [(&f.a_issues[0], Some(gotham)), (&f.a_issues[1], None)] {
        exec(
            &f.db,
            "INSERT INTO issue_locations (issue_id, location, location_id) VALUES ($1, $2, $3)",
            vec![issue.as_str().into(), "Gotham City".into(), fk.into()],
        )
        .await;
    }
    exec(
        &f.db,
        "INSERT INTO issue_locations (issue_id, location) VALUES ($1, 'gotham city ')",
        vec![f.a_mature.as_str().into()],
    )
    .await;
    exec(
        &f.db,
        "INSERT INTO issue_locations (issue_id, location) VALUES ($1, 'Metropolis')",
        vec![f.b_issues[0].as_str().into()],
    )
    .await;
    exec(
        &f.db,
        "INSERT INTO series_locations (series_id, location) VALUES ($1, 'Gotham City')",
        vec![f.series_a.into()],
    )
    .await;

    // Browse index: the global search's `q` is this substring filter.
    let (s, body) = get_json(&app, "/api/locations?q=goth", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let items = body["items"].as_array().unwrap();
    assert_eq!(items.len(), 1);
    assert_eq!(items[0]["slug"], "gotham-city");
    assert_eq!(items[0]["issue_count"], 2, "capped issue excluded");
    assert_eq!(items[0]["series_count"], 1);
    let (_, body) = get_json(&app, "/api/locations?q=metro", &f.user).await;
    assert!(
        body["items"].as_array().unwrap().is_empty(),
        "Metropolis is library-B only"
    );
    let (_, body) = get_json(&app, "/api/locations", &f.admin).await;
    assert_eq!(body["total"], 2);

    // Detail + grids.
    let (s, body) = get_json(&app, "/api/locations/gotham-city", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["kind"], "locations");
    assert_eq!(body["issue_count"], 2);
    assert_eq!(body["series_count"], 1);
    let (_, body) = get_json(&app, "/api/locations/gotham-city/issues", &f.user).await;
    assert_eq!(body["items"].as_array().unwrap().len(), 2);
    let (_, body) = get_json(&app, "/api/locations/gotham-city/series", &f.user).await;
    assert_eq!(body["items"].as_array().unwrap().len(), 1);
    let (s, _) = get_json(&app, "/api/locations/metropolis", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND, "no visible appearance");

    // The issue detail hands the chip its landing-page slug (the chips
    // read the CSV read-cache column the rollup derives from the junction).
    exec(
        &f.db,
        "UPDATE issues SET locations = 'Gotham City' WHERE id = $1",
        vec![f.a_issues[0].as_str().into()],
    )
    .await;
    use sea_orm::FromQueryResult;
    #[derive(FromQueryResult)]
    struct Slugs {
        series_slug: String,
        issue_slug: String,
    }
    let row = Slugs::find_by_statement(Statement::from_sql_and_values(
        f.db.get_database_backend(),
        "SELECT s.slug AS series_slug, i.slug AS issue_slug \
           FROM issues i JOIN series s ON s.id = i.series_id WHERE i.id = $1",
        [f.a_issues[0].clone().into()],
    ))
    .one(&f.db)
    .await
    .unwrap()
    .unwrap();
    let (s, body) = get_json(
        &app,
        &format!("/api/series/{}/issues/{}", row.series_slug, row.issue_slug),
        &f.user,
    )
    .await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(
        body["entity_slugs"]["locations"]["Gotham City"],
        "gotham-city"
    );
}

#[tokio::test]
async fn arcs_merge_fk_and_csv_rows_in_reading_order() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    let arc = add_entity(&f.db, "story_arc", "knightfall", "Knightfall").await;
    // Issue 3 is part 1 via a provider apply: `issue_arcs` row + provider
    // provenance (so the rollup must leave it alone) + the rebuilt CSV.
    exec(
        &f.db,
        "INSERT INTO issue_arcs (issue_id, arc_id, position_in_arc) VALUES ($1, $2, 1)",
        vec![f.a_issues[2].clone().into(), arc.into()],
    )
    .await;
    exec(
        &f.db,
        "UPDATE issues SET story_arc = 'Knightfall' WHERE id = $1",
        vec![f.a_issues[2].clone().into()],
    )
    .await;
    set_provenance(&f.db, &f.a_issues[2], "story_arcs", "comicvine").await;
    // Issues 1 + 2 are parts 3 + 2 via the scanner CSV read-cache only.
    exec(
        &f.db,
        "UPDATE issues SET story_arc = 'Other Arc, Knightfall', story_arc_number = '3' WHERE id = $1",
        vec![f.a_issues[0].clone().into()],
    )
    .await;
    exec(
        &f.db,
        "UPDATE issues SET story_arc = 'knightfall', story_arc_number = '2' WHERE id = $1",
        vec![f.a_issues[1].clone().into()],
    )
    .await;
    // A substring-but-not-member arc name must not match; a stale
    // file-owned link (CSV no longer names the arc) must be dropped.
    exec(
        &f.db,
        "UPDATE issues SET story_arc = 'Knightfall Aftermath' WHERE id = $1",
        vec![f.a_mature.clone().into()],
    )
    .await;
    exec(
        &f.db,
        "INSERT INTO issue_arcs (issue_id, arc_id) VALUES ($1, $2)",
        vec![f.a_mature.clone().into(), arc.into()],
    )
    .await;

    // The rollup reconciles the CSV arcs into `issue_arcs` (WP-5.5).
    server::library::scanner::metadata_rollup::rollup_series_metadata(&f.db, f.series_a)
        .await
        .unwrap();
    assert_eq!(
        scalar(
            &f.db,
            "SELECT position_in_arc::int8 AS n FROM issue_arcs WHERE issue_id = $1 AND arc_id = $2",
            vec![f.a_issues[1].clone().into(), arc.into()],
        )
        .await,
        Some(2),
        "single-arc issue takes story_arc_number as its position"
    );
    assert_eq!(
        scalar(
            &f.db,
            "SELECT position_in_arc::int8 AS n FROM issue_arcs WHERE issue_id = $1",
            vec![f.a_issues[2].clone().into()],
        )
        .await,
        Some(1),
        "provider-owned link untouched"
    );

    let (s, body) = get_json(&app, "/api/arcs/knightfall/issues", &f.admin).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let ids: Vec<&str> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["id"].as_str().unwrap())
        .collect();
    assert_eq!(
        ids,
        vec![
            f.a_issues[2].as_str(),
            f.a_issues[1].as_str(),
            f.a_issues[0].as_str()
        ]
    );
    let (_, list) = get_json(&app, "/api/arcs", &f.user).await;
    assert_eq!(list["items"][0]["issue_count"], 3);

    // OPDS arc feed is an acquisition feed with sequential nav.
    let (s, xml) = get_text(&app, "/opds/v1/arcs/knightfall", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    assert!(xml.contains("<title>Knightfall</title>"), "{xml}");
    assert_eq!(xml.matches("<entry>").count(), 3);
}

#[tokio::test]
async fn publishers_match_by_fk_or_name() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    add_entity(&f.db, "publisher", "dc-comics", "DC Comics").await;
    add_entity(&f.db, "publisher", "secret-press", "Secret Press").await;

    let (_, list) = get_json(&app, "/api/publishers", &f.user).await;
    let slugs: Vec<&str> = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i["slug"].as_str().unwrap())
        .collect();
    assert_eq!(slugs, vec!["dc-comics"]);
    let (s, _) = get_json(&app, "/api/publishers/secret-press", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (_, body) = get_json(&app, "/api/publishers/dc-comics/series", &f.user).await;
    assert_eq!(body["items"][0]["name"], "Detective Comics");
    // Publishers have no issue grid.
    let (s, _) = get_json(&app, "/api/publishers/dc-comics/issues", &f.user).await;
    assert_ne!(s, StatusCode::OK);

    let (s, xml) = get_text(&app, "/opds/v1/publishers/dc-comics", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    assert!(xml.contains("Detective Comics"), "{xml}");
}

#[tokio::test]
async fn opds_root_links_entity_feeds_and_feeds_are_acl_filtered() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    add_entity(&f.db, "character", "batman", "Batman").await;
    add_entity(&f.db, "character", "joker", "Joker").await;
    add_character(&f.db, &f.a_issues[0], "Batman", None).await;
    add_character(&f.db, &f.b_issues[0], "Joker", None).await;

    let (s, root) = get_text(&app, "/opds/v1", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    for p in ["characters", "teams", "arcs", "publishers"] {
        assert!(
            root.contains(&format!("href=\"/opds/v1/{p}\"")),
            "root feed missing /opds/v1/{p}: {root}"
        );
    }

    let (s, nav) = get_text(&app, "/opds/v1/characters", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    assert!(nav.contains("href=\"/opds/v1/characters/batman\""), "{nav}");
    assert!(
        !nav.contains("joker"),
        "hidden-library character leaked: {nav}"
    );

    let (s, acq) = get_text(&app, "/opds/v1/characters/batman", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(acq.matches("<entry>").count(), 1);
    let (s, _) = get_text(&app, "/opds/v1/characters/joker", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn rollup_mints_entity_rows_and_detail_pages_expose_slugs() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    // Scanner-shaped data with no entity rows behind it.
    add_character(&f.db, &f.a_issues[0], "Harley Quinn", None).await;
    exec(
        &f.db,
        "INSERT INTO issue_teams (issue_id, team) VALUES ($1, 'Gotham Sirens')",
        vec![f.a_issues[0].clone().into()],
    )
    .await;
    exec(
        &f.db,
        "UPDATE issues SET characters = 'Harley Quinn', teams = 'Gotham Sirens', \
         story_arc = 'Mad Love' WHERE id = $1",
        vec![f.a_issues[0].clone().into()],
    )
    .await;

    // A provider-linked row whose entity's name differs from the junction
    // text must keep its FK (fill-only-while-NULL).
    let the_batman = add_entity(&f.db, "character", "the-batman", "The Batman").await;
    add_entity(&f.db, "character", "batman", "Batman").await;
    add_character(&f.db, &f.a_issues[1], "Batman", Some(the_batman)).await;

    server::library::scanner::metadata_rollup::rollup_series_metadata(&f.db, f.series_a)
        .await
        .unwrap();

    // Id links filled by the rollup.
    let linked = |sql: &'static str| {
        let db = f.db.clone();
        let issue = f.a_issues[0].clone();
        async move { scalar(&db, sql, vec![issue.into()]).await }
    };
    assert_eq!(
        linked(
            "SELECT count(*) AS n FROM issue_characters j JOIN character e ON e.id = j.character_id \
             WHERE j.issue_id = $1 AND e.slug = 'harley-quinn'"
        )
        .await,
        Some(1)
    );
    assert_eq!(
        linked(
            "SELECT count(*) AS n FROM issue_teams j JOIN team e ON e.id = j.team_id \
             WHERE j.issue_id = $1 AND e.slug = 'gotham-sirens'"
        )
        .await,
        Some(1)
    );
    assert_eq!(
        linked(
            "SELECT count(*) AS n FROM issue_arcs j JOIN story_arc e ON e.id = j.arc_id \
             WHERE j.issue_id = $1 AND e.slug = 'mad-love'"
        )
        .await,
        Some(1)
    );
    assert_eq!(
        scalar(
            &f.db,
            "SELECT count(*) AS n FROM series s JOIN publisher e ON e.id = s.publisher_id \
             WHERE s.id = $1 AND e.slug = 'dc-comics'",
            vec![f.series_a.into()],
        )
        .await,
        Some(1)
    );
    assert_eq!(
        scalar(
            &f.db,
            "SELECT count(*) AS n FROM series_characters j JOIN character e ON e.id = j.character_id \
             WHERE j.series_id = $1 AND e.slug = 'harley-quinn'",
            vec![f.series_a.into()],
        )
        .await,
        Some(1),
        "series_characters rebuild carries the FK"
    );
    assert_eq!(
        scalar(
            &f.db,
            "SELECT count(*) AS n FROM issue_characters \
             WHERE issue_id = $1 AND character = 'Batman' AND character_id = $2",
            vec![f.a_issues[1].clone().into(), the_batman.into()],
        )
        .await,
        Some(1),
        "provider-set FK is never re-pointed by a name match"
    );
    // Idempotent: a second rollup inserts nothing and doesn't error.
    server::library::scanner::metadata_rollup::rollup_series_metadata(&f.db, f.series_a)
        .await
        .unwrap();

    let (s, body) = get_json(&app, "/api/characters/harley-quinn", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let (s, _) = get_json(&app, "/api/teams/gotham-sirens", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = get_json(&app, "/api/arcs/mad-love", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    let (s, _) = get_json(&app, "/api/publishers/dc-comics", &f.user).await;
    assert_eq!(s, StatusCode::OK);

    // Issue detail hands the chips their slugs.
    #[derive(sea_orm::FromQueryResult)]
    struct Slugs {
        series_slug: String,
        issue_slug: String,
    }
    use sea_orm::FromQueryResult;
    let row = Slugs::find_by_statement(Statement::from_sql_and_values(
        f.db.get_database_backend(),
        "SELECT s.slug AS series_slug, i.slug AS issue_slug \
           FROM issues i JOIN series s ON s.id = i.series_id WHERE i.id = $1",
        [f.a_issues[0].clone().into()],
    ))
    .one(&f.db)
    .await
    .unwrap()
    .unwrap();
    let (s, issue) = get_json(
        &app,
        &format!("/api/series/{}/issues/{}", row.series_slug, row.issue_slug),
        &f.user,
    )
    .await;
    assert_eq!(s, StatusCode::OK);
    let slugs = &issue["entity_slugs"];
    assert_eq!(
        slugs["characters"]["Harley Quinn"], "harley-quinn",
        "{issue}"
    );
    assert_eq!(slugs["teams"]["Gotham Sirens"], "gotham-sirens");
    assert_eq!(slugs["arcs"]["Mad Love"], "mad-love");

    let (s, series) = get_json(&app, &format!("/api/series/{}", row.series_slug), &f.user).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(
        series["entity_slugs"]["publishers"]["DC Comics"],
        "dc-comics"
    );
}

/// `m20270305` on pre-existing scanner data: entity rows minted, FKs /
/// `series.publisher_id` filled, CSV arcs linked for file-owned issues,
/// provider-owned arcs left alone. Rolled back and re-applied on seeded
/// data, the same way `migration_retire_user_edited.rs` exercises its
/// migration.
#[tokio::test]
async fn migration_backfills_entities_and_links() {
    use migration::MigratorTrait;
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    add_character(&f.db, &f.a_issues[0], "Poison Ivy", None).await;
    exec(
        &f.db,
        "INSERT INTO issue_teams (issue_id, team) VALUES ($1, 'Birds of Prey')",
        vec![f.a_issues[0].clone().into()],
    )
    .await;
    exec(
        &f.db,
        "UPDATE issues SET story_arc = 'No Man''s Land', story_arc_number = '4' WHERE id = $1",
        vec![f.a_issues[0].clone().into()],
    )
    .await;
    // Provider-owned arcs: CSV names an arc, but provenance says a provider
    // owns the field — the migration must not add a link for it.
    exec(
        &f.db,
        "UPDATE issues SET story_arc = 'Hush' WHERE id = $1",
        vec![f.a_issues[1].clone().into()],
    )
    .await;
    set_provenance(&f.db, &f.a_issues[1], "story_arcs", "metron").await;

    let names: Vec<String> = migration::Migrator::migrations()
        .iter()
        .map(|m| m.name().to_owned())
        .collect();
    let pos = names
        .iter()
        .position(|n| n == "m20270305_000001_entity_pages")
        .expect("migration registered");
    let steps = u32::try_from(names.len() - pos).unwrap();
    migration::Migrator::down(&f.db, Some(steps)).await.unwrap();
    migration::Migrator::up(&f.db, None).await.unwrap();

    let one = |sql: &'static str, v: Vec<sea_orm::Value>| {
        let db = f.db.clone();
        async move { scalar(&db, sql, v).await }
    };
    assert_eq!(
        one(
            "SELECT count(*) AS n FROM issue_characters j JOIN character e ON e.id = j.character_id \
             WHERE j.issue_id = $1 AND e.slug = 'poison-ivy'",
            vec![f.a_issues[0].clone().into()],
        )
        .await,
        Some(1)
    );
    assert_eq!(
        one(
            "SELECT count(*) AS n FROM issue_teams j JOIN team e ON e.id = j.team_id \
             WHERE j.issue_id = $1 AND e.slug = 'birds-of-prey'",
            vec![f.a_issues[0].clone().into()],
        )
        .await,
        Some(1)
    );
    assert_eq!(
        one(
            "SELECT j.position_in_arc::int8 AS n FROM issue_arcs j JOIN story_arc e ON e.id = j.arc_id \
             WHERE j.issue_id = $1 AND e.slug = 'no-man-s-land'",
            vec![f.a_issues[0].clone().into()],
        )
        .await,
        Some(4)
    );
    assert_eq!(
        one(
            "SELECT count(*) AS n FROM issue_arcs WHERE issue_id = $1",
            vec![f.a_issues[1].clone().into()],
        )
        .await,
        Some(0),
        "provider-owned arcs are not relinked"
    );
    assert_eq!(
        one(
            "SELECT count(*) AS n FROM series s JOIN publisher e ON e.id = s.publisher_id \
             WHERE s.id = $1 AND e.slug = 'dc-comics'",
            vec![f.series_a.into()],
        )
        .await,
        Some(1)
    );
    // And the landing page resolves through the id link.
    let (s, body) = get_json(&app, "/api/arcs/no-man-s-land/issues", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["total"], 1);
}

// ───── WP-8.4: OPDS 2.0 entity feeds ─────

/// Shape checks every OPDS 2.0 feed must pass (the same rules the
/// `opds_v2.rs` suite applies): `metadata.title`, typed links with a
/// `self`, and navigation entries / publications carrying what a client
/// needs to render and follow them.
fn assert_opds2_feed(body: &serde_json::Value) {
    assert!(body["metadata"]["title"].is_string(), "title: {body}");
    let links = body["links"].as_array().expect("links");
    for l in links {
        assert!(l["rel"].is_string() && l["href"].is_string(), "link: {l}");
        assert_eq!(l["type"], "application/opds+json", "link type: {l}");
    }
    assert!(
        links.iter().any(|l| l["rel"] == "self"),
        "self link: {body}"
    );
    for n in body["navigation"].as_array().into_iter().flatten() {
        assert!(n["title"].is_string() && n["href"].is_string(), "nav: {n}");
    }
    for p in body["publications"].as_array().into_iter().flatten() {
        assert!(p["metadata"]["title"].is_string(), "publication: {p}");
        assert!(
            p["links"]
                .as_array()
                .unwrap()
                .iter()
                .any(|l| l["rel"] == "http://opds-spec.org/acquisition"),
            "acquisition link: {p}"
        );
    }
}

#[tokio::test]
async fn opds_v2_entity_feeds_mirror_v1_and_are_acl_filtered() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    add_entity(&f.db, "character", "batman", "Batman").await;
    add_entity(&f.db, "character", "joker", "Joker").await;
    add_character(&f.db, &f.a_issues[0], "Batman", None).await;
    add_character(&f.db, &f.b_issues[0], "Joker", None).await;
    add_entity(&f.db, "team", "gotham-sirens", "Gotham Sirens").await;
    exec(
        &f.db,
        "INSERT INTO issue_teams (issue_id, team) VALUES ($1, 'Gotham Sirens')",
        vec![f.a_issues[1].clone().into()],
    )
    .await;
    add_entity(&f.db, "publisher", "dc-comics", "DC Comics").await;

    // Root navigation links all four entity feeds.
    let (s, root) = get_json(&app, "/opds/v2", &f.user).await;
    assert_eq!(s, StatusCode::OK);
    let hrefs: Vec<&str> = root["navigation"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["href"].as_str().unwrap())
        .collect();
    for p in ["characters", "teams", "arcs", "publishers"] {
        assert!(
            hrefs.contains(&format!("/opds/v2/{p}").as_str()),
            "{hrefs:?}"
        );
    }

    // Index: navigation entries, hidden-library entities excluded.
    let (s, nav) = get_json(&app, "/opds/v2/characters", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{nav}");
    assert_opds2_feed(&nav);
    let entries = nav["navigation"].as_array().unwrap();
    assert_eq!(entries.len(), 1, "{nav}");
    assert_eq!(entries[0]["href"], "/opds/v2/characters/batman");
    assert_eq!(entries[0]["title"], "Batman");
    assert_eq!(nav["metadata"]["numberOfItems"], 1);

    // Detail: the entity's issues as publications, same set as v1.
    let (s, feed) = get_json(&app, "/opds/v2/characters/batman", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{feed}");
    assert_opds2_feed(&feed);
    let pubs = feed["publications"].as_array().unwrap();
    assert_eq!(pubs.len(), 1);
    assert!(
        feed["metadata"]["identifier"]
            .as_str()
            .unwrap()
            .starts_with("urn:folio:characters:"),
        "{feed}"
    );
    let (_, v1) = get_text(&app, "/opds/v1/characters/batman", &f.user).await;
    assert_eq!(v1.matches("<entry>").count(), pubs.len());
    let (s, _) = get_json(&app, "/opds/v2/characters/joker", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND);

    let (s, team) = get_json(&app, "/opds/v2/teams/gotham-sirens", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{team}");
    assert_opds2_feed(&team);
    assert_eq!(team["publications"].as_array().unwrap().len(), 1);

    // Publishers list series as navigation.
    let (s, publisher) = get_json(&app, "/opds/v2/publishers/dc-comics", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{publisher}");
    assert_opds2_feed(&publisher);
    assert_eq!(publisher["navigation"][0]["title"], "Detective Comics");

    // A v1 entity path asked for as OPDS 2.0 now redirects to its twin.
    let req = Request::builder()
        .method(Method::GET)
        .uri("/opds/v1/characters/batman")
        .header(header::ACCEPT, "application/opds+json")
        .header(
            header::COOKIE,
            format!(
                "__Host-comic_session={}; __Host-comic_csrf={}",
                f.user.session, f.user.csrf
            ),
        )
        .body(Body::empty())
        .unwrap();
    let resp = app.router.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::PERMANENT_REDIRECT);
    assert_eq!(
        resp.headers().get(header::LOCATION).unwrap(),
        "/opds/v2/characters/batman"
    );
}

#[tokio::test]
async fn opds_v2_arc_feed_is_a_reading_order_with_sequential_links() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    let arc = add_entity(&f.db, "story_arc", "knightfall", "Knightfall").await;
    for (i, pos) in [(2usize, 1), (0, 2), (1, 3)] {
        exec(
            &f.db,
            "INSERT INTO issue_arcs (issue_id, arc_id, position_in_arc) VALUES ($1, $2, $3)",
            vec![f.a_issues[i].clone().into(), arc.into(), pos.into()],
        )
        .await;
    }
    let (s, feed) = get_json(&app, "/opds/v2/arcs/knightfall", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{feed}");
    assert_opds2_feed(&feed);
    assert_eq!(feed["metadata"]["title"], "Knightfall");
    let pubs = feed["publications"].as_array().unwrap();
    let ids: Vec<String> = pubs
        .iter()
        .map(|p| p["metadata"]["identifier"].as_str().unwrap().to_owned())
        .collect();
    let want: Vec<String> = [2, 0, 1]
        .iter()
        .map(|&i| format!("urn:folio:issue:{}", f.a_issues[i]))
        .collect();
    assert_eq!(ids, want, "arc reading order");
    // Reading-sequence feed: middle publication links both neighbours.
    let rels: Vec<&str> = pubs[1]["links"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|l| l["rel"].as_str())
        .collect();
    assert!(
        rels.contains(&"next") && rels.contains(&"previous"),
        "{rels:?}"
    );
    // Up-link to the arcs index.
    assert!(
        feed["links"]
            .as_array()
            .unwrap()
            .iter()
            .any(|l| l["rel"] == "up" && l["href"] == "/opds/v2/arcs"),
        "{feed}"
    );
}

// ───────── provider profiles + insights ─────────

use server::metadata::entity_profile::ProfileKind;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, ResponseTemplate};

async fn post(app: &TestApp, uri: &str, user: &Authed) -> (StatusCode, serde_json::Value) {
    let req = Request::builder()
        .method(Method::POST)
        .uri(uri)
        .header(
            header::COOKIE,
            format!(
                "__Host-comic_session={}; __Host-comic_csrf={}",
                user.session, user.csrf
            ),
        )
        .header("X-CSRF-Token", &user.csrf)
        .header(header::CONTENT_TYPE, "application/json")
        .body(Body::from("{}"))
        .unwrap();
    let resp = app.router.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
    let v = if bytes.is_empty() {
        serde_json::Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null)
    };
    (status, v)
}

fn json(body: serde_json::Value) -> ResponseTemplate {
    ResponseTemplate::new(200).set_body_json(body)
}

/// Metron + ComicVine wiremocks for the Batman record. Metron's detail
/// names the ComicVine id, so the ComicVine step is a direct fetch.
async fn mount_batman(metron: &MockServer, cv: &MockServer) {
    Mock::given(method("GET"))
        .and(path("/api/character/"))
        .and(query_param("name", "Batman"))
        .respond_with(json(serde_json::json!({
            "count": 2, "next": null, "previous": null,
            "results": [
                {"id": 6100, "name": "Atomic Batman"},
                {"id": 12, "name": "Batman"}
            ]
        })))
        .mount(metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/character/12/"))
        .respond_with(json(serde_json::json!({
            "id": 12, "name": "Batman", "alias": [],
            "desc": "Batman is a fictional superhero appearing in American comic books published by DC Comics.",
            "image": "https://static.metron.cloud/media/character/2018/11/11/batman.jpg",
            "creators": [{"id": 41, "name": "Bill Finger"}, {"id": 42, "name": "Bob Kane"}],
            "teams": [{"id": 1756, "name": "Batman Family"}, {"id": 2, "name": "Justice League"}],
            "universes": [{"id": 171, "name": "Prime Earth"}],
            "cv_id": 1699, "gcd_id": 18,
            "resource_url": "https://metron.cloud/character/batman/"
        })))
        .mount(metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/character/12/issue_list/"))
        .respond_with(json(serde_json::json!({
            "count": 9680, "next": null, "previous": null, "results": []
        })))
        .mount(metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/character/4005-1699"))
        .respond_with(json(serde_json::json!({
            "status_code": 1, "error": "OK",
            "results": {
                "id": 1699, "name": "Batman", "real_name": "Bruce Thomas Wayne",
                "aliases": "Bruce Wayne\nThe Dark Knight",
                "deck": "Bruce Wayne, who witnessed the murder of his parents, became the Batman.",
                "description": "<p>Lead.</p><h2>Origin</h2><p>Park Row &amp; Crime Alley.</p><table><tr><td>x</td></tr></table><h2>Golden Age</h2><p>Bob Kane.</p>",
                "gender": 1, "birth": "February 19, 1972",
                "count_of_issue_appearances": 25186,
                "first_appeared_in_issue": {"id": 109101, "name": "Detective Comics", "issue_number": "27"},
                "image": {"medium_url": "https://comicvine.gamespot.com/a/uploads/scale_medium/0/9241/788966-001.jpg"},
                "publisher": {"id": 10, "name": "DC Comics"},
                "creators": [{"id": 1, "name": "Bob Kane"}, {"id": 2, "name": "Bill Finger"}],
                "teams": [{"id": 3, "name": "Batman Family"}, {"id": 4, "name": "Justice League of America"}],
                "powers": [{"id": 5, "name": "Intellect"}, {"id": 6, "name": "Stealth"}],
                "site_detail_url": "https://comicvine.gamespot.com/batman/4005-1699/"
            }
        })))
        .mount(cv)
        .await;
}

#[tokio::test]
async fn profile_fetch_merges_metron_and_comicvine() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    mount_batman(&metron, &cv).await;
    let batman = add_entity(&f.db, "character", "batman", "Batman").await;
    add_character(&f.db, &f.a_issues[0], "Batman", Some(batman)).await;

    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Character, batman)
        .await
        .unwrap();

    let (s, body) = get_json(&app, "/api/characters/batman", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["enrichment"], "done", "{body}");
    // Entity row: ComicVine wins the short fields.
    assert_eq!(body["real_name"], "Bruce Thomas Wayne");
    assert_eq!(
        body["aliases"],
        serde_json::json!(["Bruce Wayne", "The Dark Knight"])
    );
    assert!(
        body["image_url"]
            .as_str()
            .unwrap()
            .contains("comicvine.gamespot.com")
    );
    assert!(
        body["description"]
            .as_str()
            .unwrap()
            .starts_with("Bruce Wayne, who")
    );
    // Profile: Metron's summary, ComicVine's sections + facts, both counts.
    let p = &body["profile"];
    assert!(
        p["summary"]
            .as_str()
            .unwrap()
            .starts_with("Batman is a fictional")
    );
    assert_eq!(p["sources"], serde_json::json!(["metron", "comicvine"]));
    assert_eq!(p["provider_counts"]["metron"], 9680);
    assert_eq!(p["provider_counts"]["comicvine"], 25186);
    let sections = p["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 3, "{sections:?}");
    assert_eq!(sections[0]["heading"], "");
    assert_eq!(sections[1]["heading"], "Origin");
    assert_eq!(sections[1]["paragraphs"][0], "Park Row & Crime Alley.");
    assert_eq!(sections[2]["heading"], "Golden Age");
    let facts = &p["facts"];
    assert_eq!(facts["gender"], "Male");
    assert_eq!(facts["birthday"], "February 19, 1972");
    assert_eq!(facts["publisher"], "DC Comics");
    assert_eq!(facts["first_appearance"]["label"], "Detective Comics #27");
    assert_eq!(
        facts["creators"],
        serde_json::json!(["Bob Kane", "Bill Finger"])
    );
    assert_eq!(
        facts["teams"],
        serde_json::json!([
            "Batman Family",
            "Justice League",
            "Justice League of America"
        ])
    );
    assert_eq!(facts["universes"], serde_json::json!(["Prime Earth"]));
    assert_eq!(facts["powers"], serde_json::json!(["Intellect", "Stealth"]));
    // Links: Metron's record named the ComicVine + GCD ids.
    let links: Vec<(&str, &str)> = body["links"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| {
            (
                l["source"].as_str().unwrap(),
                l["external_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        links,
        vec![("comicvine", "1699"), ("gcd", "18"), ("metron", "12")]
    );
    let n = scalar(
        &f.db,
        "SELECT count(*) AS n FROM external_ids WHERE entity_type = 'character' AND entity_id = $1",
        vec![batman.to_string().into()],
    )
    .await;
    assert_eq!(n, Some(3));
}

#[tokio::test]
async fn profile_is_queued_on_first_view_and_refreshed_by_admin() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    // No exact-name record anywhere: the fetch records why.
    Mock::given(method("GET"))
        .and(path("/api/character/"))
        .respond_with(json(serde_json::json!({"count": 0, "results": []})))
        .mount(&metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/characters/"))
        .respond_with(json(serde_json::json!({"status_code": 1, "results": []})))
        .mount(&cv)
        .await;
    let joker = add_entity(&f.db, "character", "joker", "Joker").await;
    add_character(&f.db, &f.a_issues[0], "Joker", Some(joker)).await;

    // An admin's first view queues the fetch.
    let (s, body) = get_json(&app, "/api/characters/joker", &f.admin).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["enrichment"], "pending");
    assert!(body.get("profile").is_none());
    let requested = scalar(
        &f.db,
        "SELECT count(*) AS n FROM entity_profile WHERE entity_type = 'character' \
           AND entity_id = $1 AND requested_at IS NOT NULL AND fetched_at IS NULL",
        vec![joker.into()],
    )
    .await;
    assert_eq!(requested, Some(1));

    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Character, joker)
        .await
        .unwrap();
    let (_, body) = get_json(&app, "/api/characters/joker", &f.user).await;
    assert_eq!(body["enrichment"], "failed", "{body}");
    assert_eq!(
        body["enrichment_error"],
        server::api::entity_pages::READER_PROFILE_ERROR
    );
    let (_, body) = get_json(&app, "/api/characters/joker", &f.admin).await;
    assert_eq!(body["enrichment"], "failed", "{body}");
    let err = body["enrichment_error"].as_str().unwrap();
    assert!(
        err.contains("Metron has no record") && err.contains("ComicVine has no record"),
        "{err}"
    );

    // Refresh is admin-only, audited, and resets the state to pending.
    let (s, _) = post(&app, "/api/characters/joker/profile/refresh", &f.user).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, body) = post(&app, "/api/characters/joker/profile/refresh", &f.admin).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{body}");
    let (_, body) = get_json(&app, "/api/characters/joker", &f.admin).await;
    assert_eq!(body["enrichment"], "pending", "{body}");
    let audited = scalar(
        &f.db,
        "SELECT count(*) AS n FROM audit_log WHERE action = 'admin.entity.refresh_profile' \
           AND target_id = $1",
        vec![joker.to_string().into()],
    )
    .await;
    assert_eq!(audited, Some(1));

    // Without any provider the page says so and queues nothing.
    let plain = TestApp::spawn().await;
    let g = fixture(&plain).await;
    let c = add_entity(&g.db, "character", "robin", "Robin").await;
    add_character(&g.db, &g.a_issues[0], "Robin", Some(c)).await;
    let (_, body) = get_json(&plain, "/api/characters/robin", &g.user).await;
    assert_eq!(body["enrichment"], "unavailable");
    let (s, _) = post(&plain, "/api/characters/robin/profile/refresh", &g.admin).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
}

/// A reader's page view never queues a provider fetch: it is served what
/// is cached. Only an admin's view queues one, after which the reader sees
/// it in flight and then its result.
#[tokio::test]
async fn reader_view_queues_no_profile_fetch() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    Mock::given(method("GET"))
        .and(path("/api/character/"))
        .respond_with(json(serde_json::json!({"count": 0, "results": []})))
        .mount(&metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/characters/"))
        .respond_with(json(serde_json::json!({"status_code": 1, "results": []})))
        .mount(&cv)
        .await;
    let joker = add_entity(&f.db, "character", "joker", "Joker").await;
    add_character(&f.db, &f.a_issues[0], "Joker", Some(joker)).await;
    let requested = || async {
        scalar(
            &f.db,
            "SELECT count(*) AS n FROM entity_profile WHERE entity_type = 'character' \
               AND entity_id = $1 AND requested_at IS NOT NULL",
            vec![joker.into()],
        )
        .await
    };
    let state = app.state();
    let queued_jobs = || async {
        state
            .jobs
            .queue_outstanding(&state.jobs.entity_enrich_storage)
            .await
            .unwrap()
    };

    // Reader views, twice: nothing stamped, nothing queued, nothing to wait for.
    for _ in 0..2 {
        let (s, body) = get_json(&app, "/api/characters/joker", &f.user).await;
        assert_eq!(s, StatusCode::OK, "{body}");
        assert_eq!(body["enrichment"], "unavailable", "{body}");
        assert!(body.get("profile").is_none());
    }
    assert_eq!(requested().await, Some(0), "reader view stamped a request");
    assert_eq!(queued_jobs().await, 0, "reader view queued a job");

    // An admin's view queues it.
    let (_, body) = get_json(&app, "/api/characters/joker", &f.admin).await;
    assert_eq!(body["enrichment"], "pending", "{body}");
    assert_eq!(requested().await, Some(1));
    assert_eq!(queued_jobs().await, 1, "admin view queued one job");

    // The reader now sees the admin's fetch in flight, then its result.
    let (_, body) = get_json(&app, "/api/characters/joker", &f.user).await;
    assert_eq!(body["enrichment"], "pending", "{body}");
    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Character, joker)
        .await
        .unwrap();
    let (_, body) = get_json(&app, "/api/characters/joker", &f.user).await;
    assert_eq!(body["enrichment"], "failed", "{body}");
}

#[tokio::test]
async fn insights_report_library_stats_under_the_acl() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    let batman = add_entity(&f.db, "character", "batman", "Batman").await;
    let joker = add_entity(&f.db, "character", "joker", "Joker").await;
    add_entity(&f.db, "location", "gotham-city", "Gotham City").await;
    // Batman in all three visible issues + the capped one + library B.
    for id in &f.a_issues {
        add_character(&f.db, id, "Batman", Some(batman)).await;
    }
    add_character(&f.db, &f.a_mature, "Batman", Some(batman)).await;
    add_character(&f.db, &f.b_issues[0], "Batman", None).await;
    // Joker with Batman twice (one of them capped), Gotham by name once.
    add_character(&f.db, &f.a_issues[0], "Joker", Some(joker)).await;
    add_character(&f.db, &f.a_mature, "Joker", Some(joker)).await;
    exec(
        &f.db,
        "INSERT INTO issue_locations (issue_id, location) VALUES ($1, 'gotham city')",
        vec![f.a_issues[1].as_str().into()],
    )
    .await;
    exec(
        &f.db,
        "INSERT INTO issue_credits (issue_id, role, person) VALUES ($1, 'writer', 'Bill Finger'), ($2, 'writer', 'Bill Finger'), ($2, 'penciller', 'Bob Kane')",
        vec![f.a_issues[0].as_str().into(), f.a_issues[1].as_str().into()],
    )
    .await;
    for (id, year) in f.a_issues.iter().zip([1939, 1940, 1951]) {
        exec(
            &f.db,
            "UPDATE issues SET year = $2 WHERE id = $1",
            vec![id.as_str().into(), year.into()],
        )
        .await;
    }
    exec(
        &f.db,
        "INSERT INTO progress_records (user_id, issue_id, last_page, percent, finished, updated_at) \
         VALUES ($1, $2, 10, 100, true, now())",
        vec![f.user.user_id.into(), f.a_issues[0].as_str().into()],
    )
    .await;

    let (s, body) = get_json(&app, "/api/characters/batman/insights", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["issues"], 3, "capped + library-B issues excluded");
    assert_eq!(body["series"], 1);
    assert_eq!(body["first_year"], 1939);
    assert_eq!(body["last_year"], 1951);
    assert_eq!(body["read"], 1);
    assert_eq!(body["publishers"][0]["name"], "DC Comics");
    assert_eq!(body["publishers"][0]["count"], 3);
    assert_eq!(
        body["decades"],
        serde_json::json!([{"decade": 1930, "count": 1}, {"decade": 1940, "count": 1}, {"decade": 1950, "count": 1}])
    );
    assert_eq!(body["top_series"][0]["name"], "Detective Comics");
    assert_eq!(body["top_series"][0]["count"], 3);
    assert_eq!(body["top_series"][0]["first_year"], 1939);
    // Co-stars exclude Batman himself and the capped issue.
    assert_eq!(body["characters"].as_array().unwrap().len(), 1);
    assert_eq!(body["characters"][0]["name"], "Joker");
    assert_eq!(body["characters"][0]["slug"], "joker");
    assert_eq!(body["characters"][0]["count"], 1);
    assert_eq!(
        body["locations"][0]["name"], "Gotham City",
        "name row resolves to the entity"
    );
    assert_eq!(body["locations"][0]["slug"], "gotham-city");
    let creators = body["creators"].as_array().unwrap();
    assert_eq!(creators[0]["name"], "Bill Finger");
    assert_eq!(creators[0]["count"], 2);
    assert_eq!(creators[0]["roles"], "writer");
    assert_eq!(creators[1]["name"], "Bob Kane");
    assert_eq!(creators[1]["roles"], "penciller");
    let earliest = body["earliest"].as_array().unwrap();
    assert_eq!(earliest.len(), 3);
    assert_eq!(earliest[0]["id"], f.a_issues[0], "1939 first");

    // The admin sees the capped issue too.
    let (_, body) = get_json(&app, "/api/characters/batman/insights", &f.admin).await;
    assert_eq!(body["issues"], 5);
    assert_eq!(body["characters"][0]["count"], 2);
    let (s, _) = get_json(&app, "/api/characters/nobody/insights", &f.user).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

// ───────────── locations from ComicInfo get entity rows ─────────────

/// A one-page CBZ (real PNG signature, so the page survives the content
/// sniff) carrying `comic_info` as its `ComicInfo.xml`.
fn write_cbz(path: &std::path::Path, comic_info: &str, unique_marker: u32) {
    use std::io::Write;
    let f = std::fs::File::create(path).unwrap();
    let mut zw = zip::ZipWriter::new(f);
    let opts: zip::write::SimpleFileOptions =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&unique_marker.to_le_bytes());
    png.extend(std::iter::repeat_n(0u8, 64));
    zw.start_file("page-001.png", opts).unwrap();
    zw.write_all(&png).unwrap();
    zw.start_file("ComicInfo.xml", opts).unwrap();
    zw.write_all(comic_info.as_bytes()).unwrap();
    zw.finish().unwrap();
}

fn comicinfo_with(number: u32, extra: &str) -> String {
    format!(
        r#"<?xml version="1.0"?>
<ComicInfo>
  <Series>Gotham Tales</Series>
  <Number>{number}</Number>
  <Year>2020</Year>
  {extra}
</ComicInfo>"#
    )
}

/// `/api/locations` items as `name → issue_count`.
async fn location_counts(app: &TestApp, user: &Authed) -> Vec<(String, i64)> {
    let (s, body) = get_json(app, "/api/locations", user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    let mut out: Vec<(String, i64)> = body["items"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| {
            (
                i["name"].as_str().unwrap().to_owned(),
                i["issue_count"].as_i64().unwrap(),
            )
        })
        .collect();
    out.sort();
    out
}

/// Locations that only a file's ComicInfo names get entity rows (so the
/// Locations page lists them, like characters and teams), the junction
/// rows are linked by id, and a forced rescan mints nothing twice.
#[tokio::test]
async fn file_locations_get_entity_rows_and_list_without_duplicates() {
    let app = TestApp::spawn().await;
    let admin = register(&app, "admin@example.com").await;
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("Gotham Tales (2020)");
    std::fs::create_dir_all(&folder).unwrap();
    write_cbz(
        &folder.join("Gotham Tales 001.cbz"),
        &comicinfo_with(
            1,
            "<Locations>Gotham City, Arkham Asylum</Locations><Characters>Batman</Characters>",
        ),
        1,
    );
    write_cbz(
        &folder.join("Gotham Tales 002.cbz"),
        &comicinfo_with(2, "<Locations>Gotham City</Locations>"),
        2,
    );
    let state = app.state();
    let lib_id = common::seed::LibrarySeed::new(tmp.path())
        .insert(&state.db)
        .await;
    let stats = server::library::scanner::scan_library(&state, lib_id)
        .await
        .unwrap();
    assert_eq!(stats.files_added, 2, "{stats:?}");

    let expected = vec![
        ("Arkham Asylum".to_owned(), 1),
        ("Gotham City".to_owned(), 2),
    ];
    assert_eq!(location_counts(&app, &admin).await, expected);
    let (s, body) = get_json(&app, "/api/locations/gotham-city", &admin).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["issue_count"], 2);
    assert_eq!(body["series_count"], 1);
    // Characters keep working the same way alongside.
    let (s, _) = get_json(&app, "/api/characters/batman", &admin).await;
    assert_eq!(s, StatusCode::OK);

    let db = Database::connect(&app.db_url).await.unwrap();
    let unlinked = || async {
        scalar(
            &db,
            "SELECT count(*) AS n FROM issue_locations WHERE location_id IS NULL",
            vec![],
        )
        .await
    };
    assert_eq!(unlinked().await, Some(0), "junction rows linked by id");
    assert_eq!(
        scalar(
            &db,
            "SELECT count(*) AS n FROM series_locations WHERE location_id IS NULL",
            vec![],
        )
        .await,
        Some(0),
        "series_locations rebuild carries the FK"
    );

    // A forced rescan re-ingests both files: no second entity row, same
    // counts.
    server::library::scanner::scan_library_with(&state, lib_id, true)
        .await
        .unwrap();
    assert_eq!(
        scalar(&db, "SELECT count(*) AS n FROM location", vec![]).await,
        Some(2)
    );
    assert_eq!(location_counts(&app, &admin).await, expected);
    assert_eq!(unlinked().await, Some(0));
}

/// One sidecar list is capped at `MAX_SIDECAR_LIST_ITEMS` names: an
/// oversized `<Locations>` / `<Characters>` creates that many junction and
/// entity rows, not one per listed name.
#[tokio::test]
async fn oversized_sidecar_lists_are_capped() {
    use server::library::scanner::metadata_rollup::MAX_SIDECAR_LIST_ITEMS;
    let app = TestApp::spawn().await;
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("Gotham Tales (2020)");
    std::fs::create_dir_all(&folder).unwrap();
    let over = MAX_SIDECAR_LIST_ITEMS + 25;
    let names = |prefix: &str| {
        (0..over)
            .map(|n| format!("{prefix} {n:05}"))
            .collect::<Vec<_>>()
            .join(", ")
    };
    write_cbz(
        &folder.join("Gotham Tales 001.cbz"),
        &comicinfo_with(
            1,
            &format!(
                "<Locations>{}</Locations><Characters>{}</Characters>",
                names("Place"),
                names("Hero")
            ),
        ),
        1,
    );
    let state = app.state();
    let lib_id = common::seed::LibrarySeed::new(tmp.path())
        .insert(&state.db)
        .await;
    server::library::scanner::scan_library(&state, lib_id)
        .await
        .unwrap();

    let db = Database::connect(&app.db_url).await.unwrap();
    let cap = Some(MAX_SIDECAR_LIST_ITEMS as i64);
    for sql in [
        "SELECT count(*) AS n FROM issue_locations",
        "SELECT count(*) AS n FROM location",
        "SELECT count(*) AS n FROM issue_characters",
        "SELECT count(*) AS n FROM character",
    ] {
        assert_eq!(scalar(&db, sql, vec![]).await, cap, "{sql}");
    }
    // The cap keeps the names in file order: the last ones are dropped.
    assert_eq!(
        scalar(
            &db,
            "SELECT count(*) AS n FROM location WHERE name = 'Place 00000'",
            vec![],
        )
        .await,
        Some(1)
    );
    assert_eq!(
        scalar(
            &db,
            &format!(
                "SELECT count(*) AS n FROM location WHERE name = 'Place {:05}'",
                over - 1
            ),
            vec![],
        )
        .await,
        Some(0)
    );
}

/// A user's location edit wins over the file on rescan: the pinned
/// junction rows stay, no entity row is minted from the user rows' FK
/// text, and an existing location row's display fields are left alone.
#[tokio::test]
async fn rescan_keeps_user_edited_locations() {
    let app = TestApp::spawn().await;
    let admin = register(&app, "admin@example.com").await;
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("Gotham Tales (2020)");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join("Gotham Tales 001.cbz");
    write_cbz(
        &file,
        &comicinfo_with(1, "<Locations>Gotham City</Locations>"),
        1,
    );
    let state = app.state();
    let lib_id = common::seed::LibrarySeed::new(tmp.path())
        .insert(&state.db)
        .await;
    server::library::scanner::scan_library(&state, lib_id)
        .await
        .unwrap();
    let db = Database::connect(&app.db_url).await.unwrap();
    // A provider-filled display field on the file-minted row.
    exec(
        &db,
        "UPDATE location SET description = 'Home of the Bat' WHERE slug = 'gotham-city'",
        vec![],
    )
    .await;

    use sea_orm::FromQueryResult;
    #[derive(FromQueryResult)]
    struct Slugs {
        series_slug: String,
        issue_slug: String,
    }
    let row = Slugs::find_by_statement(Statement::from_sql_and_values(
        db.get_database_backend(),
        "SELECT s.slug AS series_slug, i.slug AS issue_slug \
           FROM issues i JOIN series s ON s.id = i.series_id",
        Vec::<sea_orm::Value>::new(),
    ))
    .one(&db)
    .await
    .unwrap()
    .unwrap();
    // The user replaces the file's location through the issue editor.
    let resp = app
        .router
        .clone()
        .oneshot(
            Request::builder()
                .method(Method::PATCH)
                .uri(format!(
                    "/api/series/{}/issues/{}",
                    row.series_slug, row.issue_slug
                ))
                .header(header::CONTENT_TYPE, "application/json")
                .header(
                    header::COOKIE,
                    format!(
                        "__Host-comic_session={}; __Host-comic_csrf={}",
                        admin.session, admin.csrf
                    ),
                )
                .header("X-CSRF-Token", admin.csrf.clone())
                .body(Body::from(r#"{"locations":"Batcave"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::OK);

    // The file is retagged with other locations, then rescanned.
    write_cbz(
        &file,
        &comicinfo_with(1, "<Locations>Gotham City, Metropolis</Locations>"),
        2,
    );
    let stats = server::library::scanner::scan_library(&state, lib_id)
        .await
        .unwrap();
    assert_eq!(stats.files_updated, 1, "{stats:?}");

    assert_eq!(
        location_counts(&app, &admin).await,
        vec![("Batcave".to_owned(), 1)],
        "the user's locations stay; the file's are not re-derived"
    );
    // No entity row named after the user row's FK text, none for the
    // file-only Metropolis, and the Gotham row is untouched.
    assert_eq!(
        scalar(&db, "SELECT count(*) AS n FROM location", vec![]).await,
        Some(2),
        "Gotham City (first scan) + Batcave (user)"
    );
    assert_eq!(
        scalar(
            &db,
            "SELECT count(*) AS n FROM location \
              WHERE slug = 'gotham-city' AND description = 'Home of the Bat'",
            vec![],
        )
        .await,
        Some(1)
    );
}

/// A recorded profile-fetch failure is the provider's own error text: an
/// admin reads it, a reader gets the fixed sentence in its place.
#[tokio::test]
async fn profile_failure_detail_is_admin_only() {
    let app = TestApp::spawn_with_comicvine("cv-key", true).await;
    let f = fixture(&app).await;
    let batman = add_entity(&f.db, "character", "batman", "Batman").await;
    add_character(&f.db, &f.a_issues[0], "Batman", Some(batman)).await;
    let detail = "comicvine: request to https://provider.invalid/api failed: 503";
    entity::entity_profile::ActiveModel {
        entity_type: Set("character".to_owned()),
        entity_id: Set(batman),
        summary: Set(None),
        sections: Set(None),
        facts: Set(None),
        provider_counts: Set(None),
        sources: Set(None),
        requested_at: Set(Some(Utc::now().into())),
        fetched_at: Set(Some(Utc::now().into())),
        error: Set(Some(detail.to_owned())),
        updated_at: Set(Utc::now().into()),
    }
    .insert(&f.db)
    .await
    .unwrap();

    let (s, body) = get_json(&app, "/api/characters/batman", &f.admin).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["enrichment_error"], detail);

    let (s, body) = get_json(&app, "/api/characters/batman", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(
        body["enrichment_error"],
        server::api::entity_pages::READER_PROFILE_ERROR
    );
    assert!(!body.to_string().contains("provider.invalid"), "{body}");
}

// ───────── creator profiles (roadmap WP-9.9) ─────────

async fn add_creator(db: &DatabaseConnection, slug: &str, name: &str, issue_id: &str) -> Uuid {
    let id = add_entity(db, "person", slug, name).await;
    exec(
        db,
        "INSERT INTO issue_credits (issue_id, role, person, person_id) VALUES ($1, 'writer', $2, $3)",
        vec![issue_id.into(), name.into(), id.into()],
    )
    .await;
    id
}

fn link_pairs(body: &serde_json::Value) -> Vec<(String, String)> {
    body["links"]
        .as_array()
        .map(|a| {
            a.iter()
                .map(|l| {
                    (
                        l["source"].as_str().unwrap().to_owned(),
                        l["external_id"].as_str().unwrap().to_owned(),
                    )
                })
                .collect()
        })
        .unwrap_or_default()
}

/// A creator's profile is one merged record: Metron names the creator and
/// the ComicVine and GCD ids, ComicVine fills the wiki sections and the
/// fact sheet, including everything it holds on the person.
#[tokio::test]
async fn creator_profile_merges_metron_and_comicvine() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    Mock::given(method("GET"))
        .and(path("/api/creator/"))
        .and(query_param("name", "Bill Finger"))
        .respond_with(json(serde_json::json!({
            "count": 2, "next": null, "previous": null,
            "results": [
                {"id": 500, "name": "Bill Fingerman", "modified": "2024-01-01T00:00:00Z"},
                {"id": 41, "name": "Bill Finger", "modified": "2024-01-01T00:00:00Z"}
            ]
        })))
        .mount(&metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/api/creator/41/"))
        .respond_with(json(serde_json::json!({
            "id": 41, "name": "Bill Finger",
            "birth": "1914-02-08", "death": "1974-01-18",
            "desc": "William Finger was an American comic strip and comic book writer.",
            "image": "https://static.metron.cloud/media/creator/2018/11/11/bill-finger.jpg",
            "alias": ["William Finger"],
            "cv_id": 10996, "gcd_id": 600,
            "resource_url": "https://metron.cloud/creator/bill-finger/"
        })))
        .mount(&metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/person/4040-10996"))
        .respond_with(json(serde_json::json!({
            "status_code": 1, "error": "OK",
            "results": {
                "id": 10996, "name": "Bill Finger",
                "aliases": "Milton Finger\nWilliam Finger",
                "deck": "The uncredited co-creator of Batman.",
                "description": "<p>Lead.</p><h2>Career</h2><p>Wrote the first Batman story.</p>",
                "gender": 1,
                "birth": "1914-02-08 00:00:00",
                "death": {"date": "1974-01-18 00:00:00.000000", "timezone_type": 3, "timezone": "America/Los_Angeles"},
                "country": "United States", "hometown": "Denver, CO",
                "website": "https://example.com/finger", "email": "finger@example.com",
                "image": {"medium_url": "https://comicvine.gamespot.com/a/uploads/scale_medium/finger.jpg"},
                "created_characters": [{"id": 1699, "name": "Batman"}, {"id": 1807, "name": "Robin"}],
                "volume_credits": [
                    {"id": 18058, "name": "Detective Comics"},
                    {"id": 796, "name": "Batman"},
                    {"id": 3, "name": "World's Finest Comics"}
                ],
                "story_arc_credits": [{"id": 9, "name": "Year One"}],
                "count_of_isssue_appearances": 1432,
                "site_detail_url": "https://comicvine.gamespot.com/bill-finger/4040-10996/"
            }
        })))
        .mount(&cv)
        .await;
    let finger = add_creator(&f.db, "bill-finger", "Bill Finger", &f.a_issues[0]).await;

    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Person, finger)
        .await
        .unwrap();

    let (s, body) = get_json(&app, "/api/creators/bill-finger", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{body}");
    assert_eq!(body["enrichment"], "done", "{body}");
    // The `person` row: ComicVine wins the short fields.
    assert!(
        body["image_url"]
            .as_str()
            .unwrap()
            .contains("comicvine.gamespot.com")
    );
    assert_eq!(body["description"], "The uncredited co-creator of Batman.");
    assert_eq!(
        body["aliases"],
        serde_json::json!(["Milton Finger", "William Finger"])
    );
    // The profile: Metron's summary, ComicVine's sections and facts.
    let p = &body["profile"];
    assert!(
        p["summary"]
            .as_str()
            .unwrap()
            .starts_with("William Finger was")
    );
    assert_eq!(p["sources"], serde_json::json!(["metron", "comicvine"]));
    assert_eq!(p["provider_counts"]["comicvine"], 1432);
    assert!(p["provider_counts"].get("metron").is_none(), "{p}");
    let sections = p["sections"].as_array().unwrap();
    assert_eq!(sections.len(), 2, "{sections:?}");
    assert_eq!(sections[1]["heading"], "Career");
    let facts = &p["facts"];
    assert_eq!(facts["born"], "1914-02-08");
    assert_eq!(facts["died"], "1974-01-18");
    assert_eq!(facts["country"], "United States");
    assert_eq!(facts["hometown"], "Denver, CO");
    assert_eq!(facts["gender"], "Male");
    assert_eq!(facts["website"], "https://example.com/finger");
    assert_eq!(facts["email"], "finger@example.com");
    assert_eq!(
        facts["characters_created"],
        serde_json::json!(["Batman", "Robin"])
    );
    assert_eq!(facts["series_credits"], 3);
    assert_eq!(facts["story_arc_credits"], 1);
    assert!(
        facts.get("birthday").is_none(),
        "a character's field\n{facts}"
    );
    // Links: Metron's record named the ComicVine and GCD ids.
    assert_eq!(
        link_pairs(&body),
        vec![
            ("comicvine".to_owned(), "10996".to_owned()),
            ("gcd".to_owned(), "600".to_owned()),
            ("metron".to_owned(), "41".to_owned()),
        ]
    );

    // A second fetch goes by the linked ids: no name search this time.
    let searches_before = metron
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api/creator/")
        .count();
    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Person, finger)
        .await
        .unwrap();
    let searches_after = metron
        .received_requests()
        .await
        .unwrap()
        .iter()
        .filter(|r| r.url.path() == "/api/creator/")
        .count();
    assert_eq!(searches_before, 1);
    assert_eq!(searches_after, 1, "a linked creator is fetched by id");
}

/// GCD completes a profile by id: the id comes from an applied GCD issue
/// (or Metron's `gcd_id`), never from a name search.
#[tokio::test]
async fn gcd_fills_the_profile_of_a_creator_it_is_linked_to() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    let empty =
        || json(serde_json::json!({"count": 0, "next": null, "previous": null, "results": []}));
    Mock::given(path("/api/creator/"))
        .respond_with(empty())
        .mount(&metron)
        .await;
    common::gcd::FakeGcd::new()
        .with_record(
            "creators/600",
            serde_json::json!({
                "id": 600, "gcd_official_name": "Bill Finger", "bio": "Wrote Batman.",
                "birth_country": "us",
                "birth_date": {"value": "1914-02-08", "precision": "day"},
                "death_date": {"value": "1974-01-18", "precision": "day"},
                "name_details": [{"id": 1, "name": "Milton Finger"}],
                "awards": [{"id": 1, "name": "Will Eisner Hall of Fame", "year": 1999}]
            }),
        )
        .mount(&gcd)
        .await;
    let linked = add_creator(&f.db, "bill-finger", "Bill Finger", &f.a_issues[0]).await;
    let unlinked = add_creator(&f.db, "jane-doe", "Jane Doe", &f.a_issues[0]).await;
    server::metadata::writers::set_external_id(
        &f.db,
        "person",
        &linked.to_string(),
        &server::metadata::identifier::Identifier::with_canonical_url(
            server::metadata::identifier::Source::Gcd,
            "600",
            "person",
        ),
        server::metadata::writers::SetBy::Provider(server::metadata::identifier::Source::Gcd),
    )
    .await
    .unwrap();
    for id in [linked, unlinked] {
        let _ = server::jobs::entity_enrich::process(&app.state(), ProfileKind::Person, id).await;
    }
    let (_, body) = get_json(&app, "/api/creators/bill-finger", &f.admin).await;
    assert_eq!(body["description"], "Wrote Batman.", "{body}");
    let p = &body["profile"];
    let facts = &p["facts"];
    assert_eq!(facts["born"], "1914-02-08");
    assert_eq!(facts["country"], "United States");
    assert_eq!(facts["awards"][0], "Will Eisner Hall of Fame (1999)");
    assert!(
        link_pairs(&body).contains(&("gcd".into(), "600".into())),
        "{body}"
    );
    // The unlinked creator cost GCD nothing.
    assert_eq!(common::gcd::v2_requests(&gcd).await, ["creators/600/"]);
}

/// The lazy model, as for characters: a reader's view queues nothing, an
/// admin's first view queues one fetch, and Refresh is admin-only and
/// audited as `admin.entity.refresh_profile`.
#[tokio::test]
async fn creator_profile_is_queued_by_an_admin_view_only_and_refresh_is_audited() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    Mock::given(method("GET"))
        .and(path("/api/creator/"))
        .respond_with(json(serde_json::json!({"count": 0, "results": []})))
        .mount(&metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/people/"))
        .respond_with(json(serde_json::json!({"status_code": 1, "results": []})))
        .mount(&cv)
        .await;
    let kane = add_creator(&f.db, "bob-kane", "Bob Kane", &f.a_issues[0]).await;
    let requested = || async {
        scalar(
            &f.db,
            "SELECT count(*) AS n FROM entity_profile WHERE entity_type = 'person' \
               AND entity_id = $1 AND requested_at IS NOT NULL",
            vec![kane.into()],
        )
        .await
    };
    let state = app.state();
    let queued_jobs = || async {
        state
            .jobs
            .queue_outstanding(&state.jobs.entity_enrich_storage)
            .await
            .unwrap()
    };

    // Reader views, twice: nothing stamped, nothing queued.
    for _ in 0..2 {
        let (s, body) = get_json(&app, "/api/creators/bob-kane", &f.user).await;
        assert_eq!(s, StatusCode::OK, "{body}");
        assert_eq!(body["enrichment"], "unavailable", "{body}");
        assert!(body.get("profile").is_none());
    }
    assert_eq!(requested().await, Some(0), "reader view stamped a request");
    assert_eq!(queued_jobs().await, 0, "reader view queued a job");

    // An admin's view queues it, once.
    for _ in 0..2 {
        let (_, body) = get_json(&app, "/api/creators/bob-kane", &f.admin).await;
        assert_eq!(body["enrichment"], "pending", "{body}");
    }
    assert_eq!(requested().await, Some(1));
    assert_eq!(queued_jobs().await, 1, "admin views queued one job");
    let (_, body) = get_json(&app, "/api/creators/bob-kane", &f.user).await;
    assert_eq!(body["enrichment"], "pending", "{body}");

    // Neither provider has the name: the fetch records why.
    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Person, kane)
        .await
        .unwrap();
    let (_, body) = get_json(&app, "/api/creators/bob-kane", &f.user).await;
    assert_eq!(body["enrichment"], "failed", "{body}");
    assert_eq!(
        body["enrichment_error"],
        server::api::entity_pages::READER_PROFILE_ERROR
    );
    let (_, body) = get_json(&app, "/api/creators/bob-kane", &f.admin).await;
    let err = body["enrichment_error"].as_str().unwrap();
    assert!(
        err.contains("Metron has no creator named")
            && err.contains("ComicVine has no creator named"),
        "{err}"
    );

    // Refresh: admin only, audited, back to pending.
    let (s, _) = post(&app, "/api/creators/bob-kane/profile/refresh", &f.user).await;
    assert_eq!(s, StatusCode::FORBIDDEN);
    let (s, _) = post(&app, "/api/creators/nobody/profile/refresh", &f.admin).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    let (s, body) = post(&app, "/api/creators/bob-kane/profile/refresh", &f.admin).await;
    assert_eq!(s, StatusCode::ACCEPTED, "{body}");
    let (_, body) = get_json(&app, "/api/creators/bob-kane", &f.admin).await;
    assert_eq!(body["enrichment"], "pending", "{body}");
    let audited = scalar(
        &f.db,
        "SELECT count(*) AS n FROM audit_log WHERE action = 'admin.entity.refresh_profile' \
           AND target_type = 'person' AND target_id = $1",
        vec![kane.to_string().into()],
    )
    .await;
    assert_eq!(audited, Some(1));

    // Without any provider the page says so and Refresh has nothing to do.
    let plain = TestApp::spawn().await;
    let g = fixture(&plain).await;
    add_creator(&g.db, "bob-kane", "Bob Kane", &g.a_issues[0]).await;
    let (_, body) = get_json(&plain, "/api/creators/bob-kane", &g.admin).await;
    assert_eq!(body["enrichment"], "unavailable");
    let (s, _) = post(&plain, "/api/creators/bob-kane/profile/refresh", &g.admin).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
}

/// Two real creators can share a name, and `person` holds one row per
/// name. Of the same-named provider records, the one whose series credits
/// overlap the creator's local series is chosen: through the ComicVine
/// records Metron's creators name, and through ComicVine's own search.
#[tokio::test]
async fn same_named_creators_are_resolved_by_local_series_overlap() {
    let cv = MockServer::start().await;
    let metron = MockServer::start().await;
    let gcd = MockServer::start().await;
    let app = TestApp::spawn_with_all_providers(cv.uri(), metron.uri(), gcd.uri()).await;
    let f = fixture(&app).await;
    let cv_person = |id: i64, name: &str, issues: i64, volume: &str| {
        json(serde_json::json!({
            "status_code": 1, "error": "OK",
            "results": {
                "id": id, "name": name, "deck": format!("Record {id}."),
                "count_of_isssue_appearances": issues,
                "volume_credits": [{"id": id * 10, "name": volume}]
            }
        }))
    };

    // ── John Smith: Metron lists two; each names a ComicVine record ──
    Mock::given(method("GET"))
        .and(path("/api/creator/"))
        .and(query_param("name", "John Smith"))
        .respond_with(json(serde_json::json!({
            "count": 3, "results": [
                {"id": 7, "name": "John Smith"},
                {"id": 8, "name": "John Smith"},
                {"id": 9, "name": "John Smithson"}
            ]
        })))
        .mount(&metron)
        .await;
    for (id, cv_id) in [(7, 100), (8, 200)] {
        Mock::given(method("GET"))
            .and(path(format!("/api/creator/{id}/")))
            .respond_with(json(serde_json::json!({
                "id": id, "name": "John Smith", "desc": format!("Metron creator {id}."),
                "cv_id": cv_id
            })))
            .mount(&metron)
            .await;
    }
    // The prolific one never worked on a local series; the other did.
    Mock::given(method("GET"))
        .and(path("/person/4040-100"))
        .respond_with(cv_person(100, "John Smith", 900, "Action Comics"))
        .mount(&cv)
        .await;
    Mock::given(method("GET"))
        .and(path("/person/4040-200"))
        .respond_with(cv_person(200, "John Smith", 12, "detective  comics"))
        .mount(&cv)
        .await;
    let smith = add_creator(&f.db, "john-smith", "John Smith", &f.a_issues[0]).await;
    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Person, smith)
        .await
        .unwrap();
    let (_, body) = get_json(&app, "/api/creators/john-smith", &f.admin).await;
    assert_eq!(body["enrichment"], "done", "{body}");
    assert_eq!(
        link_pairs(&body),
        vec![
            ("comicvine".to_owned(), "200".to_owned()),
            ("metron".to_owned(), "8".to_owned()),
        ],
        "the record credited on Detective Comics, and the Metron creator that names it"
    );
    assert_eq!(body["description"], "Record 200.");
    assert_eq!(body["profile"]["summary"], "Metron creator 8.");

    // ── Jane Doe: Metron has nobody; ComicVine's search has two ──
    Mock::given(method("GET"))
        .and(path("/api/creator/"))
        .and(query_param("name", "Jane Doe"))
        .respond_with(json(serde_json::json!({"count": 0, "results": []})))
        .mount(&metron)
        .await;
    Mock::given(method("GET"))
        .and(path("/people/"))
        .and(query_param("filter", "name:Jane Doe"))
        .respond_with(json(serde_json::json!({
            "status_code": 1, "results": [
                {"id": 300, "name": "Jane Doe", "count_of_isssue_appearances": 700},
                {"id": 400, "name": "Jane Doe", "count_of_isssue_appearances": 5},
                {"id": 500, "name": "Jane Doe-Ray", "count_of_isssue_appearances": 9000}
            ]
        })))
        .mount(&cv)
        .await;
    Mock::given(method("GET"))
        .and(path("/person/4040-300"))
        .respond_with(cv_person(300, "Jane Doe", 700, "Superman"))
        .mount(&cv)
        .await;
    Mock::given(method("GET"))
        .and(path("/person/4040-400"))
        .respond_with(cv_person(400, "Jane Doe", 5, "Detective Comics"))
        .mount(&cv)
        .await;
    let doe = add_creator(&f.db, "jane-doe", "Jane Doe", &f.a_issues[1]).await;
    server::jobs::entity_enrich::process(&app.state(), ProfileKind::Person, doe)
        .await
        .unwrap();
    let (_, body) = get_json(&app, "/api/creators/jane-doe", &f.admin).await;
    assert_eq!(body["enrichment"], "done", "{body}");
    assert_eq!(
        link_pairs(&body),
        vec![("comicvine".to_owned(), "400".to_owned())]
    );
    // The inexact name was never opened.
    assert!(
        cv.received_requests()
            .await
            .unwrap()
            .iter()
            .all(|r| r.url.path() != "/person/4040-500")
    );
}

// ───────── creator insights (roadmap WP-9.10) ─────────

async fn add_credit(db: &DatabaseConnection, issue_id: &str, role: &str, name: &str, id: Uuid) {
    exec(
        db,
        "INSERT INTO issue_credits (issue_id, role, person, person_id) VALUES ($1, $2, $3, $4)",
        vec![issue_id.into(), role.into(), name.into(), id.into()],
    )
    .await;
}

/// The creator page's statistics count only what the caller can see. The
/// reader is capped at Teen in library A and has no access to library B,
/// so the Mature issue and the hidden library's issue are in nobody's
/// numbers but the admin's: totals, the publisher split, top series, the
/// characters and the collaborators alike.
#[tokio::test]
async fn creator_insights_count_only_visible_issues() {
    let app = TestApp::spawn().await;
    let f = fixture(&app).await;
    let db = &f.db;
    // Ann Writer: three visible issues of series A, its Mature issue, and
    // one issue of the hidden library's series B.
    let ann = add_entity(db, "person", "ann-writer", "Ann Writer").await;
    for issue in f.a_issues.iter().chain([&f.a_mature, &f.b_issues[0]]) {
        add_credit(db, issue, "writer", "Ann Writer", ann).await;
    }
    add_credit(db, &f.a_issues[0], "cover_artist", "Ann Writer", ann).await;
    // Collaborators: Bob on two visible issues, Mia only on the Mature one,
    // Hal only in the hidden library.
    let bob = add_entity(db, "person", "bob-artist", "Bob Artist").await;
    add_credit(db, &f.a_issues[0], "penciller", "Bob Artist", bob).await;
    add_credit(db, &f.a_issues[1], "penciller", "Bob Artist", bob).await;
    add_credit(db, &f.a_issues[1], "inker", "Bob Artist", bob).await;
    let mia = add_entity(db, "person", "mia-mature", "Mia Mature").await;
    add_credit(db, &f.a_mature, "penciller", "Mia Mature", mia).await;
    let hal = add_entity(db, "person", "hal-hidden", "Hal Hidden").await;
    add_credit(db, &f.b_issues[0], "penciller", "Hal Hidden", hal).await;
    // Characters: Batman on two visible issues and the Mature one, Ghost
    // only in the hidden library.
    let batman = add_entity(db, "character", "batman", "Batman").await;
    for issue in [&f.a_issues[0], &f.a_issues[2], &f.a_mature] {
        add_character(db, issue, "Batman", Some(batman)).await;
    }
    add_character(db, &f.b_issues[0], "Ghost", None).await;
    exec(
        db,
        "UPDATE issues SET year = CASE WHEN id = $1 THEN 1989 ELSE 1994 END WHERE id = ANY($2)",
        vec![
            f.a_issues[0].clone().into(),
            f.a_issues
                .iter()
                .chain([&f.a_mature, &f.b_issues[0]])
                .cloned()
                .collect::<Vec<_>>()
                .into(),
        ],
    )
    .await;
    // The reader finished one visible issue.
    exec(
        db,
        "INSERT INTO progress_records (user_id, issue_id, last_page, percent, finished, updated_at) \
         VALUES ($1, $2, 0, 1.0, true, now())",
        vec![f.user.user_id.into(), f.a_issues[1].clone().into()],
    )
    .await;

    let names = |v: &serde_json::Value, key: &str| -> Vec<(String, i64)> {
        v[key]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                (
                    r["name"].as_str().unwrap().to_owned(),
                    r["count"].as_i64().unwrap(),
                )
            })
            .collect()
    };

    // Admin: everything.
    let (s, all) = get_json(&app, "/api/creators/ann-writer/insights", &f.admin).await;
    assert_eq!(s, StatusCode::OK, "{all}");
    assert_eq!(all["issues"], 5, "{all}");
    assert_eq!(all["series"], 2);
    assert_eq!(all["read"], 0);
    assert_eq!(
        names(&all, "publishers"),
        vec![("DC Comics".to_owned(), 4), ("Secret Press".to_owned(), 1)]
    );
    assert_eq!(
        names(&all, "creators"),
        vec![
            ("Bob Artist".to_owned(), 2),
            ("Hal Hidden".to_owned(), 1),
            ("Mia Mature".to_owned(), 1),
        ]
    );
    assert_eq!(
        names(&all, "characters"),
        vec![("Batman".to_owned(), 3), ("Ghost".to_owned(), 1)]
    );

    // The capped reader: three issues, one series, and nobody or nothing
    // that appears only on an issue they cannot open.
    let (s, mine) = get_json(&app, "/api/creators/ann-writer/insights", &f.user).await;
    assert_eq!(s, StatusCode::OK, "{mine}");
    assert_eq!(mine["issues"], 3, "{mine}");
    assert_eq!(mine["series"], 1);
    assert_eq!(mine["read"], 1);
    assert_eq!(mine["first_year"], 1989);
    assert_eq!(mine["last_year"], 1994);
    assert_eq!(
        names(&mine, "publishers"),
        vec![("DC Comics".to_owned(), 3)]
    );
    assert_eq!(
        mine["decades"],
        serde_json::json!([{"decade": 1980, "count": 1}, {"decade": 1990, "count": 2}])
    );
    let top = mine["top_series"].as_array().unwrap();
    assert_eq!(top.len(), 1, "{top:?}");
    assert_eq!(top[0]["name"], "Detective Comics");
    assert_eq!(top[0]["count"], 3);
    assert_eq!(names(&mine, "creators"), vec![("Bob Artist".to_owned(), 2)]);
    assert_eq!(mine["creators"][0]["roles"], "inker, penciller");
    assert_eq!(mine["creators"][0]["slug"], "bob-artist");
    assert_eq!(names(&mine, "characters"), vec![("Batman".to_owned(), 2)]);
    for empty in ["teams", "locations", "arcs", "earliest"] {
        assert_eq!(mine[empty], serde_json::json!([]), "{empty}");
    }

    // A creator the reader can see nothing of is a 404, like an unknown slug.
    for slug in ["hal-hidden", "mia-mature", "nobody"] {
        let (s, _) = get_json(&app, &format!("/api/creators/{slug}/insights"), &f.user).await;
        assert_eq!(s, StatusCode::NOT_FOUND, "{slug}");
    }
    let (s, _) = get_json(&app, "/api/creators/hal-hidden/insights", &f.admin).await;
    assert_eq!(s, StatusCode::OK);

    // The list rows carry the portrait once a profile fetch stored one.
    exec(
        db,
        "UPDATE person SET image_url = 'https://img.example/ann.jpg' WHERE id = $1",
        vec![ann.into()],
    )
    .await;
    let (_, list) = get_json(&app, "/api/creators?limit=10", &f.user).await;
    let row = |name: &str| {
        list["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|r| r["person"] == name)
            .cloned()
            .unwrap_or_else(|| panic!("{name} listed: {list}"))
    };
    assert_eq!(
        row("Ann Writer")["image_url"],
        "https://img.example/ann.jpg"
    );
    assert!(row("Bob Artist").get("image_url").is_none());
    let (_, hits) = get_json(&app, "/api/people?q=Ann%20Writer", &f.user).await;
    assert_eq!(
        hits["items"][0]["image_url"], "https://img.example/ann.jpg",
        "{hits}"
    );
}
