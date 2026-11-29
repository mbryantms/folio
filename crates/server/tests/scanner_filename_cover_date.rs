//! A Mylar download with no ComicInfo cover date (`Daredevil V1964 050
//! (March 1969).cbz`) gets its year + month from the filename's
//! cover-date group, attributed `scanner_inference` — the lowest file
//! tier. A sidecar date still wins, and a rescan never replaces a
//! user-pinned or provider-set date.

mod common;

use common::TestApp;
use common::seed::LibrarySeed;
use entity::{field_provenance, issue::Entity as IssueEntity};
use sea_orm::{ActiveModelTrait, ColumnTrait, EntityTrait, QueryFilter, Set};
use server::library::scanner;
use std::io::Write;
use std::path::Path;

const FILE_NAME: &str = "Daredevil V1964 050 (March 1969).cbz";

/// One-page CBZ; `comic_info` = `None` writes no ComicInfo.xml at all.
fn write_cbz(path: &Path, comic_info: Option<&str>, unique_marker: u32) {
    let f = std::fs::File::create(path).unwrap();
    let mut zw = zip::ZipWriter::new(f);
    let opts: zip::write::SimpleFileOptions =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    let mut png = vec![0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];
    png.extend_from_slice(&unique_marker.to_le_bytes());
    png.extend(std::iter::repeat_n(0u8, 64));
    zw.start_file("page-001.png", opts).unwrap();
    zw.write_all(&png).unwrap();
    if let Some(xml) = comic_info {
        zw.start_file("ComicInfo.xml", opts).unwrap();
        zw.write_all(xml.as_bytes()).unwrap();
    }
    zw.finish().unwrap();
}

struct Fixture {
    app: TestApp,
    _tmp: tempfile::TempDir,
    file: std::path::PathBuf,
    lib_id: uuid::Uuid,
}

async fn fixture(comic_info: Option<&str>) -> Fixture {
    let app = TestApp::spawn().await;
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path().join("Daredevil (1964)");
    std::fs::create_dir_all(&folder).unwrap();
    let file = folder.join(FILE_NAME);
    write_cbz(&file, comic_info, 1);
    let lib_id = LibrarySeed::new(tmp.path()).insert(&app.state().db).await;
    let stats = scanner::scan_library(&app.state(), lib_id).await.unwrap();
    assert_eq!(stats.files_added, 1, "{stats:?}");
    Fixture {
        app,
        _tmp: tmp,
        file,
        lib_id,
    }
}

async fn only_issue(f: &Fixture) -> entity::issue::Model {
    IssueEntity::find()
        .filter(entity::issue::Column::LibraryId.eq(f.lib_id))
        .one(&f.app.state().db)
        .await
        .unwrap()
        .unwrap()
}

async fn cover_date_set_by(f: &Fixture, issue_id: &str) -> Option<String> {
    field_provenance::Entity::find()
        .filter(field_provenance::Column::EntityType.eq("issue"))
        .filter(field_provenance::Column::EntityId.eq(issue_id))
        .filter(field_provenance::Column::Field.eq("cover_date"))
        .one(&f.app.state().db)
        .await
        .unwrap()
        .map(|p| p.set_by)
}

/// Rewrite the archive with new bytes (so the rescan takes the update
/// path, not the unchanged-file skip) and rescan.
async fn retouch_and_rescan(f: &Fixture, comic_info: Option<&str>, marker: u32) {
    write_cbz(&f.file, comic_info, marker);
    let stats = scanner::scan_library(&f.app.state(), f.lib_id)
        .await
        .unwrap();
    assert_eq!(stats.files_updated, 1, "{stats:?}");
}

#[tokio::test]
async fn undated_archive_takes_the_filename_cover_date() {
    let f = fixture(None).await;
    let row = only_issue(&f).await;
    assert_eq!(row.number_raw.as_deref(), Some("050"));
    assert_eq!((row.year, row.month, row.day), (Some(1969), Some(3), None));
    assert_eq!(
        cover_date_set_by(&f, &row.id).await.as_deref(),
        Some("scanner_inference"),
        "a filename date is attributed to inference, not to the XML"
    );

    // The update path stamps it too (a rescan of changed bytes).
    retouch_and_rescan(&f, None, 2).await;
    let row = only_issue(&f).await;
    assert_eq!((row.year, row.month), (Some(1969), Some(3)));
}

#[tokio::test]
async fn comicinfo_date_wins_over_the_filename() {
    let xml = r#"<?xml version="1.0"?>
<ComicInfo>
  <Series>Daredevil</Series>
  <Number>50</Number>
  <Year>1970</Year>
  <Month>5</Month>
</ComicInfo>"#;
    let f = fixture(Some(xml)).await;
    let row = only_issue(&f).await;
    assert_eq!((row.year, row.month), (Some(1970), Some(5)));
    assert_eq!(
        cover_date_set_by(&f, &row.id).await.as_deref(),
        Some("comicinfo")
    );

    // A year-only ComicInfo is not topped up with the filename month.
    let year_only = r#"<?xml version="1.0"?>
<ComicInfo>
  <Series>Daredevil</Series>
  <Number>50</Number>
  <Year>1970</Year>
</ComicInfo>"#;
    retouch_and_rescan(&f, Some(year_only), 2).await;
    let row = only_issue(&f).await;
    assert_eq!((row.year, row.month), (Some(1970), None));

    // Dropping the ComicInfo date falls back to the filename, and the
    // provenance row follows (file tier → file tier).
    retouch_and_rescan(&f, None, 3).await;
    let row = only_issue(&f).await;
    assert_eq!((row.year, row.month), (Some(1969), Some(3)));
    assert_eq!(
        cover_date_set_by(&f, &row.id).await.as_deref(),
        Some("scanner_inference")
    );
}

#[tokio::test]
async fn rescan_keeps_a_user_pinned_date() {
    let f = fixture(None).await;
    let row = only_issue(&f).await;
    let issue_id = row.id.clone();
    let db = &f.app.state().db;

    // The issue PATCH path: row + `user` pins on year/month.
    let mut am: entity::issue::ActiveModel = row.into();
    am.year = Set(Some(1968));
    am.month = Set(Some(12));
    am.update(db).await.unwrap();
    server::metadata::writers::write_issue_user_pins(db, &issue_id, &["year", "month"])
        .await
        .unwrap();

    retouch_and_rescan(&f, None, 2).await;
    let row = only_issue(&f).await;
    assert_eq!(
        (row.year, row.month),
        (Some(1968), Some(12)),
        "the filename date never replaces a user pin"
    );
    assert_eq!(
        cover_date_set_by(&f, &issue_id).await.as_deref(),
        Some("user")
    );
}

#[tokio::test]
async fn rescan_keeps_a_provider_set_date() {
    let f = fixture(None).await;
    let row = only_issue(&f).await;
    let issue_id = row.id.clone();
    let db = &f.app.state().db;

    let mut am: entity::issue::ActiveModel = row.into();
    am.year = Set(Some(1969));
    am.month = Set(Some(1));
    am.update(db).await.unwrap();
    server::metadata::writers::write_field_provenance(
        db,
        "issue",
        &issue_id,
        server::metadata::MetadataField::CoverDate,
        server::metadata::writers::SetBy::Provider(server::metadata::identifier::Source::ComicVine),
        None,
    )
    .await
    .unwrap();

    retouch_and_rescan(&f, None, 2).await;
    let row = only_issue(&f).await;
    assert_eq!((row.year, row.month), (Some(1969), Some(1)));
    assert_eq!(
        cover_date_set_by(&f, &issue_id).await.as_deref(),
        Some("comicvine")
    );
}
