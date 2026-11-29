//! Per-file processing pipeline (spec §6).
//!
//! Hash → existence check → parse → series identity → upsert → cover thumb.
//! Lifted verbatim from the pre-Milestone-3 scanner.rs; behavior parity is
//! enforced by [`scan_dispatch`](../../../tests/scan_dispatch.rs) plus the
//! existing thumbnails / page_bytes integration tests, which still drive
//! the public `scan_library` API.
//!
//! Milestone 8 expands this with series.json / MetronInfo / volume
//! disambiguation / specials detection / hash-mismatch supersession.

use crate::library::damaged_pages::{self, ConversionDamage, DamageRecord, ResolvedDamage};
use crate::library::event_log::{Action, Category, EventCollector, Severity};
use crate::library::health::{HealthCollector, IssueKind};
use crate::library::identity::SeriesIdentityHint;
use crate::state::AppState;
use archive::{ArchiveError, ArchiveLimits};
use chrono::Utc;
use entity::{
    issue::{self, ActiveModel as IssueAM, Entity as IssueEntity, IssueState},
    library,
};
use parsers::{
    comicinfo::{ComicInfo, PageInfo},
    filename,
    metroninfo::MetronInfo,
    series_json::SeriesMetadata,
};
use sea_orm::{
    ActiveModelTrait, ColumnTrait, ConnectionTrait, EntityTrait, FromQueryResult, QueryFilter,
    QueryOrder, QuerySelect, Set, Statement, sea_query::Expr,
};
use std::collections::{BTreeMap, HashMap};
use std::path::{Path, PathBuf};
use std::time::Instant;
use uuid::Uuid;

use super::stats::ScanStats;

/// Lean per-file projection for the size+mtime fast path (audit PERF-6).
/// The full `issue::Model` carries `comic_info_raw` — often tens of KB per
/// row — and the old manifest loaded AND cloned it for every unchanged file
/// on a re-scan. The fast path only needs the fingerprint columns plus the
/// count-backfill bit, which is computed in SQL so the JSON never leaves
/// Postgres.
#[derive(FromQueryResult)]
struct RowMeta {
    file_path: String,
    file_size: i64,
    file_mtime: chrono::DateTime<chrono::FixedOffset>,
    needs_count_backfill: bool,
    /// The issue has `issue_damaged_pages` rows
    /// ([`crate::library::damaged_pages`]): prepare re-checks them when it
    /// re-reads the file, and only then queries them.
    has_damage: bool,
}

/// SQL for [`RowMeta::has_damage`].
const HAS_DAMAGE_EXPR: &str =
    "EXISTS (SELECT 1 FROM issue_damaged_pages d WHERE d.issue_id = issues.id)";

/// SQL mirror of [`row_needs_comicinfo_count_backfill`] — keep the two in
/// sync (the unit test `manifest_backfill_expr_matches_rust` pins parity).
const NEEDS_COUNT_BACKFILL_EXPR: &str = "(comicinfo_count IS NULL AND (\
     jsonb_typeof(comic_info_raw) = 'null' \
     OR (comic_info_raw ? 'count' AND comic_info_raw->'count' <> 'null'::jsonb) \
     OR (comic_info_raw ? 'Count' AND comic_info_raw->'Count' <> 'null'::jsonb)))";

pub struct IssueManifest {
    by_path: HashMap<String, RowMeta>,
}

impl IssueManifest {
    pub async fn for_paths<C: ConnectionTrait>(
        db: &C,
        paths: &[std::path::PathBuf],
    ) -> anyhow::Result<Self> {
        let path_strings = paths
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>();
        if path_strings.is_empty() {
            return Ok(Self {
                by_path: HashMap::new(),
            });
        }
        let rows = IssueEntity::find()
            .filter(issue::Column::FilePath.is_in(path_strings))
            .select_only()
            .column(issue::Column::FilePath)
            .column(issue::Column::FileSize)
            .column(issue::Column::FileMtime)
            .column_as(
                Expr::cust(NEEDS_COUNT_BACKFILL_EXPR),
                "needs_count_backfill",
            )
            .column_as(Expr::cust(HAS_DAMAGE_EXPR), "has_damage")
            .into_model::<RowMeta>()
            .all(db)
            .await?;
        Ok(Self {
            by_path: rows
                .into_iter()
                .map(|row| (row.file_path.clone(), row))
                .collect(),
        })
    }

    /// Whether the row at `path` has damaged-page records.
    pub fn has_damage(&self, path: &str) -> bool {
        self.by_path.get(path).is_some_and(|m| m.has_damage)
    }

    /// Does a row exist for this path at all?
    pub fn contains(&self, path: &str) -> bool {
        self.by_path.contains_key(path)
    }

    /// The size+mtime fast-path check, clone-free: true when a row exists,
    /// its fingerprint matches the on-disk file, and it doesn't need the
    /// comicinfo-count backfill. Mirrors [`row_metadata_is_current`] on the
    /// projected columns.
    pub fn metadata_is_current(
        &self,
        path: &str,
        size: i64,
        mtime: chrono::DateTime<chrono::Utc>,
    ) -> bool {
        self.by_path.get(path).is_some_and(|m| {
            m.file_size == size && m.file_mtime.to_utc() == mtime && !m.needs_count_backfill
        })
    }
}

/// Result of [`parse_archive`] — annotated so callers can route failures to
/// the right health bucket. Variants intentionally use the `Ok`/`Missing*`/etc
/// names from the original error space; clippy's "variant starts with enum
/// name" lint doesn't apply here.
#[expect(clippy::large_enum_variant)]
enum ArchiveOutcome {
    /// ComicInfo and (optionally) MetronInfo extracted. MetronInfo wins on
    /// overlapping fields when merged downstream (spec §4.4). `actual_pages`
    /// is the count of image entries in the archive — used to synthesize
    /// missing page metadata without trusting ComicInfo PageCount.
    Ok {
        info: ComicInfo,
        metron: Option<MetronInfo>,
        actual_pages: u32,
    },
    /// No ComicInfo.xml in the archive. `info.pages` is synthesized from the
    /// dimension probe so the reader still gets per-page metadata (image
    /// width/height + inferred `double_page`) — without it the reader would
    /// have no way to know which pages are spreads.
    MissingComicInfo {
        info: ComicInfo,
        actual_pages: u32,
    },
    /// The archive opened but its `ComicInfo.xml` didn't parse.
    Malformed(String),
    /// The file couldn't be opened as an archive at all (not a container
    /// any reader recognizes, or structurally broken past the recovery
    /// branches). Routed to `MalformedArchive`, not `MalformedComicInfo` —
    /// the operator's fix is different (replace / rename the file, not
    /// re-tag it).
    MalformedArchive(String),
    /// The reader refused the file on a protective limit or an unsafe
    /// entry name (`ArchiveError::safety_check`). Routed to
    /// `ArchiveSafetyRefusal`, not `MalformedArchive`: the file may be
    /// intact.
    Refused {
        check: archive::SafetyCheck,
        error: String,
    },
    Encrypted,
    Unreadable(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ParseMode {
    FullIngest,
    IdentityOnly,
}

impl ParseMode {
    fn probe_dimensions(self) -> bool {
        matches!(self, Self::FullIngest)
    }
}

#[derive(Debug, Default, Clone, Copy)]
struct ArchiveTiming {
    hash_ms: u64,
    archive_parse_ms: u64,
    page_probe_ms: u64,
}

/// Side-channel data the archive crate produces alongside parse
/// outcomes. Empty in the happy path; populated when the archive
/// crate had to repair the file or drop entries during open. The
/// scanner translates these into `RecoveredArchive` /
/// `SkippedArchiveEntries` health-issues so users see them in the
/// admin Health tab.
///
/// See `~/.claude/plans/recovery-visibility-1.0.md` Tranche A.
#[derive(Debug, Default)]
struct ArchiveDiagnostics {
    /// `Some(tag)` if a recovery branch fired during open. Tag values
    /// are static strings from `archive::recovery`.
    recovery: Option<&'static str>,
    /// Entries dropped from the page index by a soft defense.
    skipped: Vec<archive::SkippedEntry>,
    /// Total entries the archive crate saw (kept + dropped). Used to
    /// render "X of Y dropped" in the health-issue payload so the
    /// operator has both the count and the ratio.
    total_entries: u32,
    /// Every page's entry name and recorded CRC-32 (CBZ only; `None`
    /// elsewhere), in page order: what damaged-page records are matched
    /// against ([`crate::library::damaged_pages::resolve`]).
    page_crcs: Vec<(String, Option<u32>)>,
}

/// Per-series ingest context. Holds the immutable cluster the
/// ingest pipeline threads through; per-file inputs (`path`, the
/// optional fingerprint, the slug-set, and the mutable
/// `IngestOutputs`) stay as positional args. Introduced in
/// code-quality-cleanup M3 to close the
/// `clippy::too_many_arguments` suppression on both ingest entry
/// points.
pub struct IngestCtx<'a> {
    pub state: &'a AppState,
    pub lib: &'a library::Model,
    pub series_id: Uuid,
    /// Series folder root. Used to detect when `path` sits inside an
    /// allowlist subfolder (`Specials`/`Annuals`/…) for path-derived
    /// `special_type` classification. Pass the series folder itself
    /// even when the archive lives directly inside it.
    pub series_folder: &'a Path,
    pub manifest: Option<&'a IssueManifest>,
    /// When true, bypass the per-file size+mtime fast path so the archive
    /// is re-read and ComicInfo re-parsed even if nothing on disk changed.
    /// Used by manual "Scan issue" / "Scan series" / library force scans
    /// where the user explicitly asked for a fresh ingest (e.g. to pick up
    /// new parser fields without touching every file's mtime).
    pub force: bool,
}

/// Mutable per-batch outputs. Bundled into one struct so the call site
/// can build one `IngestOutputs` and re-pass it through the loop.
pub struct IngestOutputs<'a> {
    pub stats: &'a mut ScanStats,
    pub health: &'a mut HealthCollector,
    /// Durable per-entity manifest (observability-split M3). Issue
    /// add/update/remove/restore events are buffered here during ingest and
    /// bulk-flushed at scan finalize. Observational only — never a data write.
    pub events: &'a mut EventCollector,
}

pub async fn ingest_one<C: ConnectionTrait + sea_orm::TransactionTrait>(
    ctx: &IngestCtx<'_>,
    db: &C,
    path: &Path,
    // F-2: when `Some`, allocate new issue slugs against this in-memory
    // HashSet (pre-fetched once per series) instead of issuing a
    // `SELECT COUNT(*)` per candidate. The set is mutated as slugs are
    // chosen so successive archives in the same batch don't collide.
    // When `None`, fall back to the per-call DB allocator.
    slug_set: Option<&mut std::collections::HashSet<String>>,
    outputs: &mut IngestOutputs<'_>,
) -> anyhow::Result<()> {
    let (size, mtime) = file_fingerprint(path)?;
    ingest_one_with_fingerprint(ctx, db, path, slug_set, size, mtime, outputs).await
}

/// One archive's parsed state, ready for downstream column mapping.
/// The MetronInfo has already been merged into `info` (spec §4.4 +
/// §6.8 — MetronInfo wins on overlap), so callers see a single
/// canonical `ComicInfo`.
struct ParsedArchive {
    /// Full-file BLAKE3, or `None` when the hash was deferred to the
    /// `hash_backfill` job (first-import lazy-hash mode, WP-3.2).
    hash: Option<String>,
    info: ComicInfo,
    actual_pages: u32,
    /// `Active` for happy-path + MissingComicInfo (no ComicInfo but
    /// the archive is intact); `Encrypted` / `Malformed` for the
    /// degraded paths. Stored on `issues.state` so downstream consumers
    /// (UI, page-bytes guard) can react to the partial-data state.
    parse_state: IssueState,
    /// Full MetronInfo `<ID source="...">` map when MetronInfo.xml was
    /// present. Kept separately from `info` (which only carries the
    /// legacy CV/Metron/GTIN trio) so the per-issue ingest can write
    /// every external identifier — GCD, Marvel, LoCG, ISBN, etc. —
    /// straight to `external_ids` with `SetBy::MetronInfo`.
    /// metadata-providers-1.0 M8.
    metron_ids: Option<BTreeMap<String, String>>,
    /// Whether a `MetronInfo.xml` entry was present in the archive — tracked
    /// independently of `metron_ids` (a MetronInfo with no `<ID>` block still
    /// counts as present). Persisted to `issues.metroninfo_present` for the
    /// issue Metadata tab's source-files report.
    metroninfo_present: bool,
    /// [`MetadataField::key`] set MetronInfo won during the destructive
    /// merge into `info` — the only surviving record of which file
    /// contributed which field. Drives the `comicinfo` vs `metroninfo`
    /// attribution on the ingest's `field_provenance` writes. Empty when
    /// no MetronInfo.xml was present.
    metron_fields: std::collections::HashSet<String>,
    /// The parsed `MetronInfo` as JSON (`serde_json::to_value`), captured
    /// *before* the destructive merge so its `raw` map still lists every
    /// top-level element Folio doesn't model. Persisted to
    /// `issues.metron_info_raw` so the sidecar composer can pass those
    /// elements through on the next rewrite (WP-2.6 (c)). `None` when no
    /// MetronInfo.xml was present.
    metron_info_raw: Option<serde_json::Value>,
    /// See [`ArchiveDiagnostics::page_crcs`].
    page_crcs: Vec<(String, Option<u32>)>,
}

/// Outcome of the by-content-hash dedupe check, when no row was found
/// via the file_path index. `Moved` and `Duplicate` both rely on the
/// fingerprint matching an existing row; the difference is whether
/// the old path is still on disk.
enum DedupeOutcome {
    NotDuplicate,
    /// Boxed because `issue::Model` is ~1KB; keeping the enum
    /// discriminant cheap to pass on the happy path.
    Moved(Box<issue::Model>),
    Duplicate,
}

/// Hash + parse the archive (under the archive-work semaphore + on a
/// blocking task), translate diagnostics into health-issues, record
/// phase timings, and unwrap the `ArchiveOutcome` into a single
/// `ParsedArchive` shape. Returns `Ok(None)` for `Unreadable` — the
/// caller has nothing to write and should return `Ok(())`.
#[expect(clippy::too_many_arguments)]
async fn parse_archive_for_ingest(
    state: &AppState,
    lib: &library::Model,
    path: &Path,
    source: archive::ArchiveFile,
    size: i64,
    stats: &mut ScanStats,
    health: &mut HealthCollector,
    verify_dims: bool,
    defer_hash: bool,
) -> anyhow::Result<Option<ParsedArchive>> {
    // F-9: tunable read buffer for BLAKE3 hashing. Larger buffers reduce
    // syscall + page-cache-readahead overhead; default 1024 KB matches the
    // historical hardcoded chunk and was the right value all along — the
    // env var existed but wasn't wired until now.
    let hash_buffer_kb = state.cfg().scan_hash_buffer_kb;
    // `ArchiveLimits` is `Copy`; capture once before spawn_blocking so a
    // `COMIC_ARCHIVE_MAX_*` env override flows into the parse path.
    let archive_limits = state.cfg().archive_limits();
    let (hash, archive_outcome, timing, diagnostics) = {
        let _archive_permit = state
            .archive_work_semaphore
            .clone()
            .acquire_owned()
            .await
            .map_err(|e| anyhow::anyhow!("archive work semaphore closed: {e}"))?;
        tokio::task::spawn_blocking(move || {
            let hash_started = Instant::now();
            // WP-3.2: a deferred hash skips the full-file read entirely —
            // the archive parse below only touches the central directory,
            // the sidecar XML and the probed page headers.
            let hash = if defer_hash {
                None
            } else {
                Some(crate::library::hash::blake3_open_file(
                    source.file(),
                    hash_buffer_kb,
                )?)
            };
            let hash_ms = hash_started.elapsed().as_millis() as u64;
            let (archive_outcome, mut timing, diagnostics) =
                parse_archive_timed(source, archive_limits, verify_dims);
            timing.hash_ms = hash_ms;
            Ok::<_, anyhow::Error>((hash, archive_outcome, timing, diagnostics))
        })
        .await
        .map_err(|e| anyhow::anyhow!("archive parse task failed: {e}"))??
    };

    // Translate archive-crate diagnostics into structured health
    // issues. Both run independently of the ComicInfo outcome — a
    // file can need recovery AND have a clean ComicInfo, or be
    // partially-skipped AND have rich metadata. See Tranche A of
    // `~/.claude/plans/recovery-visibility-1.0.md`.
    if let Some(technique) = diagnostics.recovery {
        health.emit(IssueKind::RecoveredArchive {
            path: path.to_path_buf(),
            technique: technique.to_string(),
        });
    }
    if !diagnostics.skipped.is_empty() {
        // Group by reason so a file that trips multiple soft defenses
        // gets one row per defense. Two can fire today: the CBZ
        // compression-ratio cap, and the content sniff every reader
        // runs over image-named entries (`archive::image_sniff` — the
        // "ComicInfo.xml saved as -0001.jpg" publisher bug).
        let mut by_reason: std::collections::HashMap<&'static str, u32> =
            std::collections::HashMap::new();
        for s in &diagnostics.skipped {
            *by_reason.entry(s.reason).or_default() += 1;
        }
        for (reason, dropped) in by_reason {
            health.emit(IssueKind::SkippedArchiveEntries {
                path: path.to_path_buf(),
                dropped,
                total: diagnostics.total_entries,
                reason: reason.to_string(),
            });
        }
    }
    if hash.is_some() {
        stats.record_phase_parallel("hash", std::time::Duration::from_millis(timing.hash_ms));
        stats.record_bytes_hashed(size.max(0) as u64);
    }
    stats.record_phase_parallel(
        "archive_parse",
        std::time::Duration::from_millis(timing.archive_parse_ms),
    );
    stats.record_phase_parallel(
        "page_probe",
        std::time::Duration::from_millis(timing.page_probe_ms),
    );
    let (mut info, metron_opt, actual_pages, parse_state) = match archive_outcome {
        ArchiveOutcome::Ok {
            info,
            metron,
            actual_pages,
        } => (info, metron, actual_pages, IssueState::Active),
        ArchiveOutcome::MissingComicInfo { info, actual_pages } => {
            // §11: only emit a health issue when explicitly requested. Mylar/CBL
            // libraries usually have ComicInfo everywhere; loose libraries
            // don't, and we don't want to spam them.
            if lib.report_missing_comicinfo {
                health.emit(IssueKind::MissingComicInfo {
                    path: path.to_path_buf(),
                });
            }
            (info, None, actual_pages, IssueState::Active)
        }
        ArchiveOutcome::Encrypted => {
            // Audit 2026-11 N-L1: the issue row alone left a coverless card
            // with no explanation. Surface the file the same way the other
            // unreadable-container outcomes do; the row resolves through the
            // normal lifecycle once the file is replaced or removed.
            tracing::warn!(path = %path.display(), "password-protected archive");
            stats.files_encrypted += 1;
            health.emit(IssueKind::EncryptedArchive {
                path: path.to_path_buf(),
            });
            (ComicInfo::default(), None, 0, IssueState::Encrypted)
        }
        ArchiveOutcome::Malformed(e) => {
            tracing::warn!(path = %path.display(), error = %e, "malformed ComicInfo.xml");
            stats.files_malformed += 1;
            health.emit(IssueKind::MalformedComicInfo {
                path: path.to_path_buf(),
                error: e.clone(),
            });
            (ComicInfo::default(), None, 0, IssueState::Malformed)
        }
        ArchiveOutcome::MalformedArchive(e) => {
            tracing::warn!(path = %path.display(), error = %e, "malformed archive");
            stats.files_malformed += 1;
            health.emit(IssueKind::MalformedArchive {
                path: path.to_path_buf(),
                error: e.clone(),
            });
            (ComicInfo::default(), None, 0, IssueState::Malformed)
        }
        ArchiveOutcome::Refused { check, error } => {
            tracing::warn!(
                path = %path.display(),
                check = check.as_str(),
                error = %error,
                "archive refused by a safety limit",
            );
            // Same counter and parse state as a malformed archive: the
            // file did not ingest as readable. The finding says why.
            stats.files_malformed += 1;
            health.emit(IssueKind::ArchiveSafetyRefusal {
                path: path.to_path_buf(),
                check: check.as_str().to_owned(),
                error,
            });
            (ComicInfo::default(), None, 0, IssueState::Malformed)
        }
        ArchiveOutcome::Unreadable(e) => {
            tracing::warn!(path = %path.display(), error = %e, "io error reading archive");
            stats.files_skipped += 1;
            health.emit(IssueKind::UnreadableArchive {
                path: path.to_path_buf(),
                error: e,
            });
            return Ok(None);
        }
    };

    // CQ-TEST-4 (audit 2026-07): a structurally valid archive with zero
    // image entries used to ingest as a silent 0-page issue — openable in
    // the reader, never turnable, invisible to the operator. Surface it.
    // Parse-failure states already emitted their own (severity-error) rows.
    if actual_pages == 0 && parse_state == IssueState::Active {
        health.emit(IssueKind::NoPages {
            path: path.to_path_buf(),
        });
    }

    // Merge MetronInfo over ComicInfo for the overlapping fields (spec §4.4 +
    // §6.8: MetronInfo wins).
    let metron_fields = match &metron_opt {
        Some(m) => merge_metron_into_comicinfo(&mut info, m),
        None => std::collections::HashSet::new(),
    };

    let metron_ids = metron_opt.as_ref().map(|m| m.ids.clone());
    let metroninfo_present = metron_opt.is_some();
    // `merge_metron_into_comicinfo` only reads `m`, so the struct (and its
    // `raw` passthrough map) is still intact here.
    let metron_info_raw = metron_opt
        .as_ref()
        .and_then(|m| serde_json::to_value(m).ok());

    Ok(Some(ParsedArchive {
        hash,
        info,
        actual_pages,
        parse_state,
        metron_ids,
        metroninfo_present,
        metron_fields,
        metron_info_raw,
        page_crcs: diagnostics.page_crcs,
    }))
}

/// Open `path` for ingest through the no-follow walk from the library root
/// (`library::no_follow`). `Ok(None)` when the file is refused, already
/// counted and reported: a symbolic link (swapped in after the folder walk)
/// is logged and skipped without a finding, as the issue rescan does, so
/// the next folder walk opens the `SymlinkSkipped` finding and reconciles
/// the row; a non-regular file or a path outside the root is an
/// `UnreadableFile` finding. A missing file or an I/O error is an `Err`,
/// as the hash read used to report it.
///
/// Also returns the file's size and modification time taken from the open
/// handle (`fstat`, on the blocking pool), so the row's fingerprint, the
/// hash and the parse all describe the same file.
async fn open_for_ingest(
    lib: &library::Model,
    path: &Path,
    stats: &mut ScanStats,
    health: &mut HealthCollector,
) -> anyhow::Result<Option<(archive::ArchiveFile, Fingerprint)>> {
    use crate::library::no_follow::{Refusal, open_library_file};
    let root = PathBuf::from(&lib.root_path);
    let p = path.to_path_buf();
    let opened = tokio::task::spawn_blocking(move || {
        open_library_file(&root, &p).and_then(|f| {
            let meta = f.metadata().map_err(Refusal::Io)?;
            let fingerprint =
                fingerprint_of(&meta).map_err(|e| Refusal::Io(std::io::Error::other(e)))?;
            use std::os::unix::fs::MetadataExt;
            Ok((f, fingerprint, (meta.dev(), meta.ino())))
        })
    })
    .await
    .map_err(|e| anyhow::anyhow!("ingest open task failed: {e}"))?;
    match opened {
        Ok((f, fingerprint, identity)) => Ok(Some((
            archive::ArchiveFile::new(f, path).with_identity(identity),
            fingerprint,
        ))),
        Err(Refusal::Symlink) => {
            tracing::info!(
                library_id = %lib.id,
                path = %path.display(),
                "scanner: ingest skipped a symbolic link (links are never followed)"
            );
            stats.files_skipped += 1;
            Ok(None)
        }
        Err(reason @ (Refusal::NotRegular | Refusal::OutsideRoot)) => {
            tracing::warn!(
                library_id = %lib.id,
                path = %path.display(),
                reason = %reason,
                "scanner: ingest refused a file"
            );
            stats.files_skipped += 1;
            health.emit(IssueKind::UnreadableFile {
                path: path.to_path_buf(),
                error: reason.to_string(),
            });
            Ok(None)
        }
        Err(Refusal::Missing) => Err(anyhow::Error::new(std::io::Error::new(
            std::io::ErrorKind::NotFound,
            format!("{} is missing", path.display()),
        ))),
        Err(Refusal::Io(e)) => Err(e.into()),
        Err(Refusal::Lookup(e)) => Err(anyhow::anyhow!("library lookup failed: {e}")),
    }
}

/// Outcome of attempting a scan-time CBR/CB7→CBZ conversion.
#[derive(Debug)]
enum CbrIngestAction {
    /// Converted to this `.cbz`; caller should ingest it. The report lists
    /// the pages written from damaged entries (usually none).
    Converted(std::path::PathBuf, ConversionDamage),
    /// A `.cbz` twin already existed; skip the `.cbr` without a health issue.
    SkipDuplicate,
    /// Conversion couldn't run (malformed/encrypted/IO); caller falls back
    /// to the `UnsupportedArchiveFormat` skip.
    SkipUnsupported,
    /// The file can never be read this way (a multi-part RAR set): a
    /// `MalformedArchive` finding with this reason.
    SkipMalformed(String),
    /// The RAR / 7z reader refused the file on a protective limit or an
    /// unsafe entry name: an `ArchiveSafetyRefusal` finding, not the
    /// "turn conversion on" advice of `UnsupportedArchiveFormat` (it is
    /// already on).
    SkipRefused {
        check: archive::SafetyCheck,
        error: String,
    },
}

/// How a failed conversion is reported. Split out of [`convert_for_ingest`]
/// so each error shape is testable without a fixture that trips it.
fn classify_convert_error(e: &super::cbr_convert::CbrConvertError) -> Option<CbrIngestAction> {
    use super::cbr_convert::CbrConvertError;
    let CbrConvertError::Rewrite(crate::archive_rewrite::RewriteError::ArchiveErr(ae)) = e else {
        return None;
    };
    if ae.is_multi_volume_rar() {
        return Some(CbrIngestAction::SkipMalformed(
            archive::cbr::MULTI_VOLUME_MESSAGE.to_owned(),
        ));
    }
    if let Some(check) = ae.safety_check() {
        return Some(CbrIngestAction::SkipRefused {
            check,
            error: ae.to_string(),
        });
    }
    // A file the reader could not read past (a damaged header, or a page
    // even the salvaging read cannot recover) is damaged, not a format the
    // library could ingest by turning conversion on: say so, with the
    // reader's reason (the converter names the page).
    match ae {
        archive::ArchiveError::Malformed(msg) => Some(CbrIngestAction::SkipMalformed(format!(
            "damaged archive: {msg}"
        ))),
        _ => None,
    }
}

/// The read-only container formats the scanner can convert to `.cbz`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum ConvertibleFormat {
    Cbr,
    Cb7,
}

impl ConvertibleFormat {
    fn ext(self) -> &'static str {
        match self {
            Self::Cbr => "cbr",
            Self::Cb7 => "cb7",
        }
    }
}

/// Whether this library wants files of `format` auto-converted to `.cbz` on
/// scan. Requires the format's own opt-in flag (`auto_convert_cbr_on_scan` /
/// `auto_convert_cb7_on_scan` — separate so consenting to RAR rewrites never
/// extends to 7z), the master writeback prerequisite, and a writable mount
/// (rewrites would fail mid-swap on a read-only mount).
fn conversion_eligible(lib: &library::Model, format: ConvertibleFormat) -> bool {
    let opted_in = match format {
        ConvertibleFormat::Cbr => lib.auto_convert_cbr_on_scan,
        ConvertibleFormat::Cb7 => lib.auto_convert_cb7_on_scan,
    };
    opted_in
        && lib.allow_archive_writeback
        && crate::archive_rewrite::mount_writable(Path::new(&lib.root_path))
}

/// Convert a `.cbr` / `.cb7` to a sibling `.cbz` under the archive-work
/// semaphore (on a blocking task — RAR/7z decompression is CPU/IO heavy).
/// Conversion failures are soft: they map to a skip rather than aborting the
/// scan chunk. Only infrastructure failures (semaphore closed, join panic)
/// propagate.
async fn convert_for_ingest(
    state: &AppState,
    lib: &library::Model,
    path: &Path,
    format: ConvertibleFormat,
) -> anyhow::Result<CbrIngestAction> {
    let limits = state.cfg().archive_limits();
    let src = path.to_path_buf();
    let root = PathBuf::from(&lib.root_path);
    let _permit = state
        .archive_work_semaphore
        .clone()
        .acquire_owned()
        .await
        .map_err(|e| anyhow::anyhow!("archive work semaphore closed: {e}"))?;
    let result = tokio::task::spawn_blocking(move || {
        let root = crate::library::no_follow::LibraryRoot::resolve(root);
        let converted = match format {
            // A page that fails its checksum is written as what survived
            // and reported, not a reason to leave the issue out
            // (`library::damaged_pages`). CB7 has no salvaging read; the
            // same call converts it strictly.
            ConvertibleFormat::Cbr | ConvertibleFormat::Cb7 => {
                super::cbr_convert::convert_to_cbz_salvaging(&root, &src, limits)
            }
        };
        // The scanner has no row to repoint before the original's old name
        // goes: it ingests the `.cbz` next (a row for the old name, if any,
        // is reconciled as missing), so the conversion is settled at once.
        converted.map(|(c, report)| (c.finish().target, report))
    })
    .await
    .map_err(|e| anyhow::anyhow!("{} convert task failed: {e}", format.ext()))?;
    let ext = format.ext();
    match result {
        Ok((dst, report)) => {
            tracing::info!(src = %path.display(), cbz = %dst.display(), ext, "scanner: converted to CBZ");
            for d in &report.pages {
                tracing::warn!(
                    src = %path.display(),
                    entry = %d.source_entry,
                    written = %d.entry_name,
                    kind = d.kind.as_str(),
                    declared = d.declared_size,
                    recovered = d.recovered_size,
                    "scanner: converted with a damaged page",
                );
            }
            Ok(CbrIngestAction::Converted(dst, report))
        }
        Err(super::cbr_convert::CbrConvertError::DestinationExists(dst)) => {
            tracing::info!(
                src = %path.display(),
                cbz = %dst.display(),
                ext,
                "scanner: .cbz twin already exists; skipping conversion",
            );
            Ok(CbrIngestAction::SkipDuplicate)
        }
        // A multi-part RAR set is never read (its other parts would be
        // opened by name), and a reader refusal on a safety limit is not a
        // format problem: both are reported with their own finding, not as
        // a format the library could convert by turning an option on.
        Err(e) => match classify_convert_error(&e) {
            Some(action) => {
                tracing::info!(path = %path.display(), ext, error = %e, "scanner: archive not converted");
                Ok(action)
            }
            None => {
                tracing::warn!(path = %path.display(), ext, error = %e, "scanner: conversion to CBZ failed");
                Ok(CbrIngestAction::SkipUnsupported)
            }
        },
    }
}

/// Stamp `library.cbr_convert_confirmed_at` on first conversion so the page
/// editor stops prompting for the format change. Uses a `WHERE … IS NULL`
/// guard so it no-ops after the first conversion and is safe under the
/// parallel scan workers. Best-effort: a failure here only affects the UI
/// prompt, not the conversion itself.
async fn stamp_cbr_confirmed(state: &AppState, lib: &library::Model) {
    use sea_orm::sea_query::Expr;
    if lib.cbr_convert_confirmed_at.is_some() {
        return;
    }
    let now = Utc::now().fixed_offset();
    let res = library::Entity::update_many()
        .col_expr(library::Column::CbrConvertConfirmedAt, Expr::value(now))
        .col_expr(library::Column::UpdatedAt, Expr::value(now))
        .filter(library::Column::Id.eq(lib.id))
        .filter(library::Column::CbrConvertConfirmedAt.is_null())
        .exec(&state.db)
        .await;
    if let Err(e) = res {
        tracing::warn!(library_id = %lib.id, error = %e, "scanner: cbr_convert_confirmed_at stamp failed");
    }
}

/// Check whether the file's content fingerprint matches a row that
/// the per-path lookup didn't find. Two cases:
///
/// - The matching row's `file_path` is stale (file moved on disk):
///   stamp `issue_paths` with the old location, return `Moved` so the
///   caller updates the existing row in place.
/// - The matching row's `file_path` still exists: this is a true
///   duplicate; emit a health issue, increment the dup counter, and
///   return `Duplicate` so the caller bails before INSERT and avoids
///   a primary-key conflict that would roll back the chunk.
///
/// Filters by `content_hash` rather than `id` so retagged rows (where
/// `id` is the historical first-insert hash but diverges from the live
/// `content_hash`) are still detected as the same logical issue.
///
/// **Library-scoped** (WP-3.3, audit DI-21): only rows in the *same*
/// library count. The same file living in two libraries is two issues —
/// one per library — not a duplicate (before WP-3.3 the second library's
/// copy was skipped with a `DuplicateContent` health row).
///
/// Honours `library.dedupe_by_content`: when the flag is off, a second
/// live copy in the same library is ingested as its own issue instead of
/// being skipped (the Duplicates page then surfaces the pair). Move
/// detection runs either way.
async fn dedupe_by_content_hash<C: ConnectionTrait>(
    db: &C,
    lib: &library::Model,
    content_hash: &str,
    series_id: Uuid,
    path: &Path,
    health: &mut HealthCollector,
    stats: &mut ScanStats,
) -> anyhow::Result<DedupeOutcome> {
    let path_str = path.to_string_lossy();
    // Project the two columns this decision needs (scanner-perf F-5): this
    // runs once per *new* file, and the full `issue::Model` carries
    // `comic_info_raw` — kilobytes per row that nothing here reads. The
    // moved-file branch below is the only one that needs the whole row,
    // and it is rare enough to pay a second, by-primary-key SELECT.
    let prior = IssueEntity::find()
        .filter(issue::Column::LibraryId.eq(lib.id))
        .filter(issue::Column::ContentHash.eq(content_hash))
        .order_by_asc(issue::Column::Id)
        .select_only()
        .columns([issue::Column::Id, issue::Column::FilePath])
        .into_tuple::<(String, String)>()
        .one(db)
        .await?;
    let Some((prior_id, prior_path)) = prior else {
        return Ok(DedupeOutcome::NotDuplicate);
    };
    let previous_path = std::path::Path::new(&prior_path);
    if prior_path != path_str && !previous_path.exists() {
        // The caller updates the moved row in place, so hand it the full
        // model. Load it before recording the old path: a row that
        // vanished in between (hard purge) is simply not a prior.
        let Some(prior) = IssueEntity::find_by_id(&prior_id).one(db).await? else {
            return Ok(DedupeOutcome::NotDuplicate);
        };
        remember_moved_issue_path(db, &prior.id, &prior.file_path, &path_str).await?;
        Ok(DedupeOutcome::Moved(Box::new(prior)))
    } else if !lib.dedupe_by_content {
        Ok(DedupeOutcome::NotDuplicate)
    } else {
        health.emit(IssueKind::DuplicateContent {
            path_a: std::path::PathBuf::from(&prior_path),
            path_b: path.to_path_buf(),
        });
        stats.files_duplicate += 1;
        tracing::info!(
            series_id = %series_id,
            kept = %prior_path,
            duplicate = %path.display(),
            "scanner: skipping duplicate (same content hash as existing issue)",
        );
        Ok(DedupeOutcome::Duplicate)
    }
}

/// One archive, end to end: [`prepare_ingest`] then [`persist_prepared`]
/// on the same connection. The scanner calls the two halves itself (the
/// folder batches since post-audit T1.2, the issue rescan since B10) so a
/// transaction opens only after the archive was read; do not pass a
/// transaction here, or it stays open through the whole archive read.
pub async fn ingest_one_with_fingerprint<C: ConnectionTrait + sea_orm::TransactionTrait>(
    ctx: &IngestCtx<'_>,
    db: &C,
    path: &Path,
    slug_set: Option<&mut std::collections::HashSet<String>>,
    size: i64,
    mtime: chrono::DateTime<chrono::Utc>,
    outputs: &mut IngestOutputs<'_>,
) -> anyhow::Result<()> {
    match prepare_ingest(ctx, db, path, size, mtime, outputs).await? {
        Some(prepared) => persist_prepared(ctx, db, prepared, slug_set, outputs).await,
        None => Ok(()),
    }
}

/// Everything [`ingest_one_with_fingerprint`] knows about an archive
/// before it writes a row: the slow, DB-free half (fingerprint fast path,
/// CBR/CB7 conversion, full-file hash, archive parse, page probes, and
/// the per-page hashes an anchor re-resolve needs) has run. Holds no file
/// handle and no page bytes: the size, mtime, content hash and page
/// hashes were all read from one handle, closed before this is returned.
/// Opaque to callers; hand it to [`persist_prepared`].
pub struct PreparedIngest {
    path: PathBuf,
    path_str: String,
    size: i64,
    mtime: chrono::DateTime<chrono::Utc>,
    existing: Option<issue::Model>,
    hash: String,
    hash_pending: bool,
    /// `(device, inode)` of the handle prepare read: the file the row's
    /// size, mtime and content hash describe. For a converted CBR / CB7
    /// it is the new `.cbz`'s, the file actually hashed.
    identity: FileIdentity,
    parsed: ParsedArchive,
    /// The per-page hashes a content change may re-anchor hashed markers
    /// and progress with (see [`prepare_page_hashes`]); `NotNeeded` for
    /// the common case.
    page_hashes: PreparedPageHashes,
    /// The issue's damaged-page records matched against this file
    /// ([`crate::library::damaged_pages`]): `Some` when there were records
    /// to check (from the issue's rows, or a conversion that just wrote
    /// damaged pages) — persist stores exactly these, so an empty list
    /// clears them; `None` leaves the rows alone.
    damage: Option<Vec<ResolvedDamage>>,
}

impl PreparedIngest {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Record a conversion's damaged pages on this (freshly converted)
    /// file, matched against its pages, and report each one.
    fn attach_conversion_damage(
        &mut self,
        report: &ConversionDamage,
        health: &mut HealthCollector,
    ) {
        if report.pages.is_empty() {
            return;
        }
        let records = DamageRecord::from_conversion(report);
        let resolved = damaged_pages::resolve(&records, &self.parsed.page_crcs);
        emit_damage(health, &self.path, &resolved);
        self.damage = Some(resolved);
    }
}

/// One `DamagedPage` finding per damaged page still in the file.
fn emit_damage(health: &mut HealthCollector, path: &Path, resolved: &[ResolvedDamage]) {
    for d in resolved {
        health.emit(IssueKind::DamagedPage {
            path: path.to_path_buf(),
            page_index: d.page_index,
            entry: d.record.entry_name.clone(),
            kind: d.record.kind.clone(),
            reason: d.record.reason.clone(),
        });
    }
}

/// Persist half of the damaged-page records: store what prepare matched,
/// or — for a row just adopted from a moved file, which prepare could not
/// know — check the adopted issue's own records against this file.
async fn settle_damage<C: ConnectionTrait>(
    db: &C,
    issue_id: &str,
    damage: Option<Vec<ResolvedDamage>>,
    adopted: bool,
    page_crcs: &[(String, Option<u32>)],
    path: &Path,
    health: &mut HealthCollector,
) -> anyhow::Result<()> {
    let resolved = match damage {
        Some(d) => d,
        None if adopted => {
            let records = damaged_pages::load_for_issue(db, issue_id).await?;
            if records.is_empty() {
                return Ok(());
            }
            let resolved = damaged_pages::resolve(&records, page_crcs);
            emit_damage(health, path, &resolved);
            resolved
        }
        None => return Ok(()),
    };
    damaged_pages::store(db, issue_id, &resolved).await?;
    Ok(())
}

/// First half of [`ingest_one_with_fingerprint`]: returns `None` when the
/// file needs no row write this scan (size+mtime fast path, skipped /
/// unsupported / unreadable archive — all already counted and reported
/// on `outputs`). `db` is only read (the existing-row lookup when the
/// manifest cannot answer); the caller may pass the pool.
pub async fn prepare_ingest<C: ConnectionTrait>(
    ctx: &IngestCtx<'_>,
    db: &C,
    path: &Path,
    size: i64,
    mtime: chrono::DateTime<chrono::Utc>,
    outputs: &mut IngestOutputs<'_>,
) -> anyhow::Result<Option<PreparedIngest>> {
    let IngestCtx {
        state,
        lib,
        series_id,
        series_folder,
        manifest,
        force,
    } = *ctx;
    // Reborrow the mutable outputs once at the top so the function body
    // can keep referring to `stats` / `health` directly instead of
    // `outputs.stats` / `outputs.health` at every site.
    let stats: &mut ScanStats = &mut *outputs.stats;
    let health: &mut HealthCollector = &mut *outputs.health;
    let events: &mut EventCollector = &mut *outputs.events;
    let path_str = path.to_string_lossy().into_owned();

    // Existing row? If size+mtime match, skip re-hash (spec §9.1 fast path).
    //
    // PERF-6: with a manifest, the fast path runs against the projected
    // fingerprint columns — no full-`Model` load, no clone. Only files that
    // are new/changed/backfill-pending (the ones about to pay a hash +
    // archive parse anyway) fetch their full row for the update path below.
    if !force
        && let Some(manifest) = manifest
        && manifest.metadata_is_current(&path_str, size, mtime)
    {
        stats.files_unchanged += 1;
        // The archive isn't being re-opened, so any open health issue tied to
        // this file (MissingComicInfo, MalformedComicInfo, …) won't be
        // re-emitted by the rest of `process_file`. Tell the collector so the
        // auto-resolve sweep at scan end leaves it alone.
        health.touch_file(path);
        return Ok(None);
    }
    let existing = if let Some(manifest) = manifest
        && !manifest.contains(&path_str)
    {
        // Manifest says no row exists — skip the pointless point query.
        None
    } else {
        IssueEntity::find()
            .filter(issue::Column::FilePath.eq(path_str.clone()))
            .one(db)
            .await?
    };
    if !force
        && let Some(row) = &existing
        && row_metadata_is_current(row, size, mtime)
    {
        // No-manifest fallback fast path (single-file scans).
        stats.files_unchanged += 1;
        health.touch_file(path);
        return Ok(None);
    }

    // Spec §10.1 UnsupportedArchiveFormat — a container we can't ingest
    // directly. RAR and 7z have read-only readers but no writer (and no
    // random-access page streaming): when the library opts into
    // `auto_convert_cbr_on_scan` / `auto_convert_cb7_on_scan` (and writeback
    // is enabled on a writable mount) we convert the file to a sibling
    // `.cbz` in place — keeping the original as `.cbr.bak` / `.cb7.bak` —
    // and ingest the `.cbz` instead. Otherwise the file is skipped with the
    // health issue.
    //
    // The *container* is what matters, not the extension. A RAR named
    // `.cbz` (common in the wild; every mainstream reader sniffs and opens
    // it) is the same read-only format wearing the wrong name, so it takes
    // the same gate — converting in place to a real ZIP at its own path
    // (original kept as `.cbz.bak`) — instead of the zip reader choking on
    // it and the file landing as a misleading `MalformedComicInfo`. The
    // sniff is a 512-byte read, only paid by files already past the
    // size+mtime fast path; an I/O failure falls through so the normal path
    // reports `UnreadableArchive`.
    //
    // Every read below (the sniff, the hash, the parse) goes through one
    // handle opened by the no-follow walk from the library root
    // (`library::no_follow`): the bytes ingested are the file that was
    // checked, never a name opened again.
    let Some((source, (size, mtime))) = open_for_ingest(lib, path, stats, health).await? else {
        return Ok(None);
    };
    let ext_lower = path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase);
    let convertible = match ext_lower.as_deref() {
        Some("cbr") => Some(ConvertibleFormat::Cbr),
        Some("cb7") => Some(ConvertibleFormat::Cb7),
        Some("cbz") | Some("cbt") => match archive::container::detect_container(&source) {
            Ok(archive::container::Container::Rar) => Some(ConvertibleFormat::Cbr),
            Ok(archive::container::Container::SevenZ) => Some(ConvertibleFormat::Cb7),
            _ => None,
        },
        _ => None,
    };
    if let Some(format) = convertible {
        if conversion_eligible(lib, format) {
            // The converter opens the source and its folder itself, through
            // the same no-follow walk; this handle is not needed.
            drop(source);
            match convert_for_ingest(state, lib, path, format).await? {
                CbrIngestAction::Converted(dst, report) => {
                    stats.files_converted += 1;
                    let e = events
                        .build(
                            Category::File,
                            Action::Converted,
                            Severity::Info,
                            format!(
                                "Converted {} → {}",
                                path.display(),
                                dst.file_name()
                                    .map(|n| n.to_string_lossy())
                                    .unwrap_or_default()
                            ),
                        )
                        .detail(serde_json::json!({
                            "from": path.to_string_lossy(),
                            "to": dst.to_string_lossy(),
                        }));
                    events.push(e);
                    // The original is now `<name>.cbr.bak` / `.cb7.bak` (or
                    // `.cbz.bak` for a mislabeled file converted in place) —
                    // not a recognized extension, so it won't re-enumerate and
                    // conversion never re-fires. For CBR, stamp the library's
                    // first-conversion ack so the page editor stops prompting
                    // (CB7 has no page-editor path). Then ingest the fresh
                    // `.cbz` normally — it takes the usual hash/parse/insert
                    // path and creates a new issue row.
                    if format == ConvertibleFormat::Cbr {
                        stamp_cbr_confirmed(state, lib).await;
                    }
                    let (size, mtime) = file_fingerprint(&dst)?;
                    let mut prepared =
                        Box::pin(prepare_ingest(ctx, db, &dst, size, mtime, outputs)).await?;
                    if let Some(p) = prepared.as_mut() {
                        p.attach_conversion_damage(&report, outputs.health);
                    }
                    return Ok(prepared);
                }
                // A `.cbz` twin already exists — leave it to the normal
                // path; skip the source quietly (likely a duplicate).
                CbrIngestAction::SkipDuplicate => {
                    stats.files_skipped += 1;
                    return Ok(None);
                }
                CbrIngestAction::SkipMalformed(error) => {
                    stats.files_skipped += 1;
                    health.emit(IssueKind::MalformedArchive {
                        path: path.to_path_buf(),
                        error,
                    });
                    return Ok(None);
                }
                CbrIngestAction::SkipRefused { check, error } => {
                    stats.files_skipped += 1;
                    health.emit(IssueKind::ArchiveSafetyRefusal {
                        path: path.to_path_buf(),
                        check: check.as_str().to_owned(),
                        error,
                    });
                    return Ok(None);
                }
                // Conversion failed (malformed, encrypted, IO):
                // fall through to the same skip + health issue as when
                // conversion is disabled.
                CbrIngestAction::SkipUnsupported => {}
            }
        }
        stats.files_skipped += 1;
        health.emit(IssueKind::UnsupportedArchiveFormat {
            path: path.to_path_buf(),
            ext: format.ext().to_owned(),
        });
        return Ok(None);
    }

    // The file's bytes changed under an existing row (page edit, external
    // retag): ComicInfo's `<Pages>` block survives page rewrites verbatim,
    // so its declared per-page dimensions can describe pixels that no
    // longer exist. Force the dimension probe so `apply_dimension_probe`
    // corrects stale width/height/double_page from the actual archive.
    // New rows keep the metadata-completeness gate (probing every page of
    // a well-tagged first-time library would dominate cold scans).
    let verify_dims = existing
        .as_ref()
        .is_some_and(|row| !row_matches_file(row, size, mtime));

    // WP-3.2 first-import lazy-hash mode: a file with no row yet, in a
    // library that opted in and has never completed a full scan, skips
    // the full-file BLAKE3. Existing rows (changed bytes, retags) always
    // hash so `content_hash` stays truthful for them.
    let defer_hash = existing.is_none() && lazy_hash_eligible(lib);

    // The page hashes below read this same handle (an `Arc` clone, no
    // reopen); it closes when this function returns. Its identity was taken
    // at the open (`open_for_ingest`), so this costs no system call.
    let identity = source.identity()?;
    let page_source = source.clone();
    let Some(parsed) = parse_archive_for_ingest(
        state,
        lib,
        path,
        source,
        size,
        stats,
        health,
        verify_dims,
        defer_hash,
    )
    .await?
    else {
        return Ok(None);
    };
    // Pending rows carry a size+mtime fingerprint of the path as both id
    // and `content_hash` placeholder (`hash_algorithm = 0`); the backfill
    // job swaps in the real BLAKE3 and re-runs the dedupe check. The id
    // stays pinned forever after, exactly like a retagged row's.
    let (hash, hash_pending) = match parsed.hash.clone() {
        Some(h) => (h, false),
        None => (lazy_fingerprint(&path_str, size, mtime), true),
    };
    let page_hashes = if resolved_page_count(&parsed).is_some_and(|n| n > 0) {
        prepare_page_hashes(
            ctx,
            db,
            page_source,
            (path, (size, mtime)),
            existing.as_ref(),
            (&hash, hash_pending),
            stats,
        )
        .await
    } else {
        // No pages: nothing to re-anchor (persist applies the same test).
        PreparedPageHashes::NotNeeded
    };
    // Damaged-page records of the issue this file belongs to: re-checked
    // against the file just read (the manifest says which rows have any,
    // so a scan queries them only for those).
    let damage = match existing.as_ref() {
        Some(row) if manifest.is_none_or(|m| m.has_damage(&path_str)) => {
            let records = damaged_pages::load_for_issue(db, &row.id).await?;
            if records.is_empty() {
                None
            } else {
                let resolved = damaged_pages::resolve(&records, &parsed.page_crcs);
                emit_damage(health, path, &resolved);
                Some(resolved)
            }
        }
        _ => None,
    };
    // `series_id` / `series_folder` are persist-phase inputs.
    let _ = (series_id, series_folder);
    Ok(Some(PreparedIngest {
        path: path.to_path_buf(),
        path_str,
        size,
        mtime,
        existing,
        hash,
        hash_pending,
        identity,
        parsed,
        page_hashes,
        damage,
    }))
}

/// The issue's page count as ingest records it: the image entries found
/// in the archive, else ComicInfo's `<PageCount>` (unreadable / encrypted
/// / malformed archives find none). See the comment at its use in
/// [`persist_prepared`].
fn resolved_page_count(parsed: &ParsedArchive) -> Option<i32> {
    if parsed.actual_pages > 0 {
        Some(parsed.actual_pages as i32)
    } else {
        parsed.info.page_count
    }
}

/// What the prepare phase knows about the per-page hashes of the file it
/// read (B10). Persist uses them to re-anchor hashed markers and progress
/// when new bytes land under an issue (WP-6.2).
#[derive(Debug)]
enum PreparedPageHashes {
    /// Prepare saw no anchor that could need them (see
    /// [`prepare_page_hashes`]). If persist finds one anyway — it was
    /// written between the two phases — it reads them itself
    /// ([`reread_page_hashes`]).
    NotNeeded,
    /// Prepare tried and a page could not be read: anchors take the
    /// ordinal map, as an unreadable page always has.
    ReadFailed,
    /// Hex BLAKE3 of every page, in page order (~90 bytes per page), read
    /// from the handle the row's size, mtime and content hash came from.
    Read(Vec<String>),
}

/// The per-page hashes [`persist_prepared`] hands to
/// `page_remap::reanchor_issue` when new bytes land under an issue whose
/// markers or progress carry a page hash (WP-6.2). Computed here, in the
/// prepare phase, on `src` — the handle the row's size, mtime and content
/// hash were read from — so the batch transaction holds no archive read
/// (B10) and the hashes always describe the file version the row records.
///
/// [`PreparedPageHashes::NotNeeded`] when no anchor can need them, by the
/// same tests persist applies (the caller already skipped a file with no
/// pages): an existing row whose size+mtime
/// still match (no content change); a pending (lazy-hash) file, which
/// skips move detection; or no hashed anchor on the issue. A new file is
/// hashed only in the moved-file case ([`moved_row_needs_page_hashes`]).
/// A database error while deciding is logged and the pages are read
/// anyway: the file is not at fault, and reading is always safe.
async fn prepare_page_hashes<C: ConnectionTrait>(
    ctx: &IngestCtx<'_>,
    db: &C,
    src: archive::ArchiveFile,
    (path, (size, mtime)): (&Path, Fingerprint),
    existing: Option<&issue::Model>,
    (hash, hash_pending): (&str, bool),
    stats: &mut ScanStats,
) -> PreparedPageHashes {
    let needed = match existing {
        Some(row) if row_matches_file(row, size, mtime) => Ok(false),
        Some(row) => crate::reading::page_remap::issue_has_hashed_anchors(db, &row.id).await,
        None if hash_pending => Ok(false),
        None => moved_row_needs_page_hashes(db, ctx.lib.id, hash, path, (size, mtime)).await,
    };
    let needed = needed.unwrap_or_else(|e| {
        tracing::warn!(
            path = %path.display(),
            error = %e,
            "scan: could not tell whether page hashes are needed; reading them",
        );
        true
    });
    if !needed {
        return PreparedPageHashes::NotNeeded;
    }
    stats.files_page_hashed += 1;
    match crate::reading::page_hash::hash_all_pages(ctx.state, src).await {
        Some(hashes) => PreparedPageHashes::Read(hashes),
        None => PreparedPageHashes::ReadFailed,
    }
}

/// Whether a new file is the moved-file case persist will re-anchor: the
/// row `dedupe_by_content_hash` would pick for this content hash (lowest
/// id in the library) is at another path that no longer exists — so
/// persist adopts it — its recorded size + mtime differ from this file's
/// — so persist sees a content change (a plain rename keeps both) — and
/// it has a marker or progress row carrying a page hash. One indexed
/// query plus, only when such a row exists, one stat; a copy whose
/// original is still on disk is never read.
async fn moved_row_needs_page_hashes<C: ConnectionTrait>(
    db: &C,
    library_id: Uuid,
    content_hash: &str,
    path: &Path,
    (size, mtime): Fingerprint,
) -> Result<bool, sea_orm::DbErr> {
    let row = db
        .query_one_raw(Statement::from_sql_and_values(
            db.get_database_backend(),
            "SELECT i.file_path, i.file_size, i.file_mtime, \
                    (EXISTS (SELECT 1 FROM markers m \
                              WHERE m.issue_id = i.id AND m.page_hash IS NOT NULL) \
                     OR EXISTS (SELECT 1 FROM progress_records p \
                                 WHERE p.issue_id = i.id AND p.page_hash IS NOT NULL)) AS hashed \
             FROM issues i \
             WHERE i.library_id = $1 AND i.content_hash = $2 \
             ORDER BY i.id LIMIT 1",
            [library_id.into(), content_hash.into()],
        ))
        .await?;
    let Some(row) = row else {
        return Ok(false);
    };
    let prior_path: String = row.try_get("", "file_path")?;
    let prior_size: i64 = row.try_get("", "file_size")?;
    let prior_mtime: chrono::DateTime<chrono::FixedOffset> = row.try_get("", "file_mtime")?;
    let hashed: bool = row.try_get("", "hashed")?;
    if !hashed
        || (prior_size == size && prior_mtime.to_utc() == mtime)
        || prior_path == path.to_string_lossy()
    {
        return Ok(false);
    }
    let prior = PathBuf::from(prior_path);
    let gone = tokio::task::spawn_blocking(move || !prior.exists())
        .await
        .unwrap_or(true);
    Ok(gone)
}

/// The page hashes persist needs when a hashed anchor appeared after
/// prepare decided none was needed (written between the two phases).
/// Reopens the file through the no-follow walk and hashes it only when
/// the handle's size and mtime are the ones the row records and its
/// device and inode are the ones prepare hashed, so the hashes describe
/// that file version; otherwise, or when a page cannot be read, `None`
/// (the ordinal map places the anchors, as for an unreadable file). Runs
/// inside the transaction, but only in this rare case, and takes no
/// archive-work permit there.
async fn reread_page_hashes(
    state: &AppState,
    lib: &library::Model,
    path: &Path,
    (size, mtime): Fingerprint,
    identity: FileIdentity,
) -> Option<Vec<String>> {
    let root = PathBuf::from(&lib.root_path);
    let p = path.to_path_buf();
    let opened = tokio::task::spawn_blocking(move || {
        use std::os::unix::fs::MetadataExt;
        let f = crate::library::no_follow::open_library_file(&root, &p).ok()?;
        let meta = f.metadata().ok()?;
        let fp = fingerprint_of(&meta).ok()?;
        Some((f, fp, (meta.dev(), meta.ino())))
    })
    .await
    .ok()
    .flatten();
    // Which check refused the read, logged so a mount whose inode numbers
    // are not stable (every second read refused, anchors keep their page
    // number) can be told from a file that really changed.
    let refused = match &opened {
        None => Some("open"),
        Some((_, fp, _)) if *fp != (size, mtime) => Some("fingerprint"),
        Some((_, _, id)) if *id != identity => Some("identity"),
        Some(_) => None,
    };
    match (opened, refused) {
        // Size and mtime alone pass a same-size replacement by rename on a
        // filesystem with coarse timestamps (FAT, SMB: 2 s); the device and
        // inode prepare hashed must match too.
        (Some((f, _, id)), None) => {
            // No archive-work permit: this runs inside the batch
            // transaction (see `hash_all_pages_without_permit`).
            crate::reading::page_hash::hash_all_pages_without_permit(
                state,
                archive::ArchiveFile::new(f, path).with_identity(id),
            )
            .await
        }
        (_, check) => {
            tracing::info!(
                path = %path.display(),
                check = check.unwrap_or("open"),
                "scan: file changed or unreadable since prepare; anchors use the ordinal map",
            );
            None
        }
    }
}

// Filename inference fills gaps. M7: honor per-library
// ComicTagger-style toggles for leading-number stripping and
// assume-issue-one.

/// Second half of [`ingest_one_with_fingerprint`]: the DB writes for a
/// [`PreparedIngest`]. Short — every slow step already happened in
/// [`prepare_ingest`] — so the caller can run it inside a batch
/// transaction opened *after* the whole batch was prepared (post-audit
/// T1.2).
pub async fn persist_prepared<C: ConnectionTrait + sea_orm::TransactionTrait>(
    ctx: &IngestCtx<'_>,
    db: &C,
    prepared: PreparedIngest,
    slug_set: Option<&mut std::collections::HashSet<String>>,
    outputs: &mut IngestOutputs<'_>,
) -> anyhow::Result<()> {
    let IngestCtx {
        state,
        lib,
        series_id,
        series_folder,
        manifest: _,
        force,
    } = *ctx;
    let stats: &mut ScanStats = &mut *outputs.stats;
    let health: &mut HealthCollector = &mut *outputs.health;
    let events: &mut EventCollector = &mut *outputs.events;
    let PreparedIngest {
        path,
        path_str,
        size,
        mtime,
        existing,
        hash,
        hash_pending,
        identity,
        page_hashes,
        parsed:
            ParsedArchive {
                hash: _,
                info,
                actual_pages,
                parse_state,
                metron_ids,
                metroninfo_present,
                metron_fields,
                metron_info_raw,
                page_crcs,
            },
        damage,
    } = prepared;
    let path: &Path = &path;
    let mut existing = existing;
    let _ = force;

    let leaf = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let inferred = filename::infer_with_opts(leaf, filename_opts(lib));

    let series_publisher = info.publisher.clone().or(inferred.publisher.clone());

    // Volume + publisher are the two fields where filename/folder
    // inference backstops the sidecar XML — resolve them once (both
    // stamp branches used to duplicate the expression) and remember
    // which side won so the provenance rows attribute honestly
    // (`comicinfo`/`metroninfo` vs `scanner_inference`).
    let volume_from_file = info
        .volume
        .filter(|&v| filename::plausible_volume(v, info.year))
        .is_some();
    let resolved_volume = info
        .volume
        .filter(|&v| filename::plausible_volume(v, info.year))
        .or(inferred.volume);
    let publisher_from_file = info
        .publisher
        .as_deref()
        .is_some_and(|s| !s.trim().is_empty());
    let publisher_present = publisher_from_file
        || inferred
            .publisher
            .as_deref()
            .is_some_and(|s| !s.trim().is_empty());

    // Cover date: the archive's ComicInfo / MetronInfo date when it has
    // any part of one, else the filename's `(Month YYYY)` / `(YYYY-MM)`
    // group (Mylar names undated downloads `X V1964 050 (March 1969)`).
    // All-or-nothing: a sidecar year is never topped up with a filename
    // month. A bare `(1964)` is not a cover date (it is as often the
    // series' start year), so it never reaches here.
    let cover_date_from_file = info.year.is_some() || info.month.is_some() || info.day.is_some();
    let (cover_year, cover_month, cover_day) = if cover_date_from_file {
        (info.year, info.month, info.day)
    } else {
        inferred
            .cover_date
            .map_or((None, None, None), |d| (Some(d.year), Some(d.month), None))
    };

    // Per-field provenance consequences of this parse — computed once,
    // written after whichever stamp branch runs.
    let (prov_pairs, prov_absent) = file_provenance_plan(
        &info,
        &metron_fields,
        FileInferred {
            volume_present: resolved_volume.is_some(),
            volume_from_file,
            publisher_present,
            publisher_from_file,
            cover_date_present: cover_year.is_some(),
            cover_date_from_file,
        },
    );

    // Build issue. (Series identity was resolved by the caller in process_folder.)
    let number_raw = info
        .number
        .clone()
        .or(inferred.number.clone())
        .filter(|s| !s.is_empty());
    let sort_number = number_raw.as_deref().and_then(parse_sort_number);
    // Cheap clone kept for the event-log label: `number_raw` is moved into the
    // issue ActiveModel further down (both the add and update branches), so we
    // can't borrow it for the manifest summary after that point.
    let number_label = number_raw.clone();

    let comic_info_raw = serde_json::to_value(&info)?;
    let pages_json = serde_json::to_value(&info.pages)?;

    // Authoritative page count: the actual number of image entries we found
    // in the archive, not ComicInfo `<PageCount>`. Publisher metadata is
    // sometimes off by one (extra cover slot, unused trailing entry, etc.),
    // and the strip-thumbnail worker can only encode pages that exist on
    // disk — so trusting `<PageCount>` makes the readiness denominator
    // chase a number that can never be reached. The original ComicInfo
    // value is still preserved verbatim in `comic_info_raw` for reference.
    // For unreadable / encrypted / malformed archives `actual_pages == 0`,
    // and we fall back to whatever ComicInfo claimed (likely also missing).
    // (`resolved_page_count` mirrors this for the prepare phase.)
    let resolved_page_count = if actual_pages > 0 {
        Some(actual_pages as i32)
    } else {
        info.page_count
    };

    // Spec §6.5 + nested-folders M2.5: classify specials/annuals/one-shots.
    // Path-derived hint fires when the archive lives in an allowlist
    // subfolder (e.g. `Series/Specials/Artbook 1.cbz`); the immediate
    // parent's name drives the classification. Pass `None` when the
    // archive sits directly in the series folder so the existing
    // filename/format heuristics still run unchanged.
    let parent_folder_name = path
        .parent()
        .filter(|p| *p != series_folder)
        .and_then(|p| p.file_name())
        .and_then(|n| n.to_str());
    // The series folder's own name decides whether a marker is a marker:
    // in `The Amazing Spider-Man Annual (1965)` every file says "Annual"
    // because that *is* the series, so none of them is a special.
    // Membership is folder-pinned, so the folder name (not this file's
    // `<Series>`, which an annual under `Batman/Annuals/` also sets to
    // "Batman Annual") is the identity to compare against.
    let series_folder_name = series_folder.file_name().and_then(|n| n.to_str());
    let special_type = detect_special_type(
        info.format.as_deref(),
        leaf,
        number_raw.is_some(),
        parent_folder_name,
        series_folder_name,
    )
    .map(|s| s.to_string());

    let now = Utc::now().fixed_offset();

    // Dedupe-by-content fires only when the per-path lookup missed.
    // `order_by_asc(Id)` inside the helper keeps the choice
    // deterministic if two rows transiently share a hash. A pending
    // (lazy) row has no content hash to compare yet — `hash_backfill`
    // re-runs this check once the real hash lands.
    let mut adopted = false;
    if existing.is_none() && !hash_pending {
        match dedupe_by_content_hash(db, lib, &hash, series_id, path, health, stats).await? {
            DedupeOutcome::NotDuplicate => {}
            DedupeOutcome::Moved(prior) => {
                existing = Some(*prior);
                adopted = true;
            }
            DedupeOutcome::Duplicate => return Ok(()),
        }
    }

    if let Some(row) = existing {
        // Fields the user has overridden are sticky: the scanner
        // refreshes everything else from ComicInfo but leaves these
        // alone. The pin store is `field_provenance` (`set_by='user'`),
        // kept current by provider applies (an `override_user_edits`
        // apply overwrites the row, so the follow-up writeback rescan
        // ingests the overridden value instead of deadlocking on a
        // stale pin). Columns without a `MetadataField` slot
        // (sort_number, alternate_series, black_and_white) and
        // `number_raw` are pinned under their column key —
        // `writers::ISSUE_COLUMN_PIN_KEYS` (WP-3.7 retired the
        // legacy per-issue JSON pin list those keys used to live in).
        // Decision D4 (roadmap WP-2.5): on rescan a file-tier value never
        // replaces a value the user OR a provider set. `field_provenance`
        // records the tier per field; a column whose row is not
        // file-sourced (`user` or a provider name) is protected. The
        // provenance writer already refused to downgrade such rows —
        // this keeps the *columns* consistent with them.
        // `summary` / `description` alias the same column (PATCH pins
        // write `summary`; provider applies write `description`) —
        // accept either, mirroring the composer's pin check.
        //
        // Writeback libraries (both archive flags on) invert D4 for the
        // provider tier only: there the archive is canonical and Folio
        // itself composed its XML, so a provider value recorded at or
        // before the issue's `last_sidecar_rewrite_at` is *in* the file
        // — ingest it (the rewrite job stamps an apply's provenance at
        // the rewrite instant). Protection still holds for a provider
        // value the XML never received (DB-direct fallback for a refused
        // CBR/CB7, or applied before writeback was switched on): its row
        // is newer than the last sidecar rewrite, or there is none.
        // User pins protect unconditionally (user > provider > file).
        let provenance =
            crate::metadata::writers::fetch_field_provenance_tiers(db, "issue", &row.id).await?;
        let sidecar_canonical = lib.allow_archive_writeback && lib.metadata_writeback_enabled;
        let last_sidecar_rewrite_at = row.last_sidecar_rewrite_at;
        let protected = |f: crate::metadata::MetadataField| {
            let owned = |k: &str| {
                provenance.get(k).is_some_and(|p| {
                    if p.set_by == "user" {
                        return true;
                    }
                    if crate::metadata::writers::is_file_tier_set_by(&p.set_by) {
                        return false;
                    }
                    let carried_by_xml = sidecar_canonical
                        && last_sidecar_rewrite_at.is_some_and(|at| p.set_at <= at);
                    !carried_by_xml
                })
            };
            owned(&f.key())
                || (matches!(f, crate::metadata::MetadataField::Description) && owned("summary"))
        };
        let user_pinned = |k: &str| provenance.get(k).is_some_and(|p| p.set_by == "user");
        use crate::metadata::MetadataField as F;
        // Junctions the rollup must leave alone (their rows were written
        // by a provider apply or a user edit; the CSV read-cache columns
        // above are gated the same way).
        let protected_junctions: std::collections::HashSet<F> = [
            F::Credits,
            F::Characters,
            F::Teams,
            F::Locations,
            F::Genres,
            F::Tags,
        ]
        .into_iter()
        .filter(|f| protected(*f))
        .collect();
        // Track whether the actual file contents changed. Force scans go
        // through this branch even when size+mtime match — in that case
        // there's no point invalidating thumbnails, since the rendered
        // pages haven't changed. Decided here so the conditional below
        // doesn't have to inspect the active model.
        let content_changed = !row_matches_file(&row, size, mtime);
        // `row.id` is the stable identifier set at first insert. Keep it
        // pinned — never `Set(...)` it — so when bytes change (retag with
        // ComicTagger, etc.) the UPDATE's WHERE clause still matches.
        // `content_hash` carries the live fingerprint instead.
        let row_id = row.id.clone();
        let prev_page_count = row.page_count;
        // A row re-homed to another series leaves its old one: that
        // series' derived age rating is recomputed after the update (the
        // new series' is, by its own rollup).
        let left_series = (row.series_id != series_id).then_some(row.series_id);
        let mut am: IssueAM = row.into();
        am.library_id = Set(lib.id);
        am.series_id = Set(series_id);
        am.file_path = Set(path_str.clone());
        am.file_size = Set(size);
        am.file_mtime = Set(mtime.fixed_offset());
        am.state = Set(parse_state);
        am.content_hash = Set(hash);
        // The update path always hashes, so a row that was still pending
        // (lazy first import, then retagged) is now settled.
        am.hash_algorithm = Set(HASH_ALGORITHM_BLAKE3);
        am.special_type = Set(special_type.clone());
        am.metroninfo_present = Set(Some(metroninfo_present));
        am.metron_info_raw = Set(metron_info_raw.clone());
        if !protected(F::Title) {
            am.title = Set(info.title.clone());
        }
        if !user_pinned("sort_number") {
            am.sort_number = Set(sort_number);
        }
        // `number_raw` is pinned under its column key by a PATCH; the
        // `number` slot is what a provider apply records (audit 2026-11
        // N-M8), so both are honoured through the tier gate.
        if !user_pinned("number_raw") && !protected(F::Number) {
            am.number_raw = Set(number_raw);
        }
        // ComicInfo `<Volume>` and MetronInfo carry the same Mylar3
        // `V<year>` pollution as filenames. Gate every source through
        // `plausible_volume` so year-stamped values get dropped at
        // ingest — same rule already applied to `inferred.volume`
        // (resolved once above, alongside the provenance attribution).
        if !protected(F::Volume) {
            am.volume = Set(resolved_volume);
        }
        if !protected(F::CoverDate) {
            am.year = Set(cover_year);
            am.month = Set(cover_month);
            am.day = Set(cover_day);
        }
        if !protected(F::Description) {
            am.summary = Set(info.summary.clone());
        }
        if !protected(F::Notes) {
            am.notes = Set(info.notes.clone());
        }
        if !protected(F::LanguageCode) {
            am.language_code = Set(info.language_iso.clone());
        }
        if !protected(F::Format) {
            am.format = Set(info.format.clone());
        }
        if !user_pinned("black_and_white") {
            am.black_and_white = Set(info.black_and_white);
        }
        if !protected(F::Manga) {
            am.manga = Set(info.manga.clone());
        }
        if !protected(F::AgeRating) {
            am.age_rating = Set(info.age_rating.clone());
        }
        am.page_count = Set(resolved_page_count);
        // M6: stamp the cover-page index from ComicInfo's
        // `<Page Type="FrontCover"/>` marker. Re-stamp on every
        // ingest so a ComicInfo edit that moves the cover triggers
        // a fresh thumbnail extraction (handled by the
        // content_changed branch below — `thumbnail_version = 0`
        // re-enqueues the post-scan thumb job which re-reads this
        // column for the page index). A user cover pick
        // (`PATCH …/cover`, post-audit T4.2) pins the column; the
        // file's marker then never moves it.
        if !user_pinned("cover_page_index") {
            am.cover_page_index =
                Set(parsers::comicinfo::front_cover_page_index(&info.pages).unwrap_or(0));
        }
        am.pages = Set(pages_json);
        am.comic_info_raw = Set(comic_info_raw);
        if !user_pinned("alternate_series") {
            am.alternate_series = Set(info.alternate_series.clone());
        }
        if !protected(F::StoryArcs) {
            am.story_arc = Set(info.story_arc.clone());
            am.story_arc_number = Set(info.story_arc_number.clone());
        }
        if !protected(F::Characters) {
            am.characters = Set(info.characters.clone());
        }
        if !protected(F::Teams) {
            am.teams = Set(info.teams.clone());
        }
        if !protected(F::Locations) {
            am.locations = Set(info.locations.clone());
        }
        if !protected(F::Tags) {
            am.tags = Set(info.tags.clone());
        }
        if !protected(F::Genres) {
            am.genre = Set(info.genre.clone());
        }
        if !protected(F::Credits) {
            am.writer = Set(info.writer.clone());
            am.penciller = Set(info.penciller.clone());
            am.inker = Set(info.inker.clone());
            am.colorist = Set(info.colorist.clone());
            am.letterer = Set(info.letterer.clone());
            am.cover_artist = Set(info.cover_artist.clone());
            am.editor = Set(info.editor.clone());
            am.translator = Set(info.translator.clone());
        }
        if !protected(F::Publisher) {
            am.publisher = Set(info.publisher.clone().or(series_publisher.clone()));
        }
        if !protected(F::Imprint) {
            am.imprint = Set(info.imprint.clone());
        }
        if !protected(F::ScanInformation) {
            am.scan_information = Set(info.scan_information.clone());
        }
        if !protected(F::CommunityRating) {
            am.community_rating = Set(info.community_rating);
        }
        // `review` has no MetadataField slot and no provider writes it;
        // it stays file-owned.
        am.review = Set(info.review.clone());
        // `web_url` is the `WebUrl` slot's key, so the PATCH pin and a
        // provider apply's row both go through the tier gate.
        if !protected(F::WebUrl) {
            am.web_url = Set(info.web.clone());
        }
        // External-ID writes (CV / Metron / GTIN from ComicInfo) move
        // to the external_ids table via writers::set_legacy_id_trio.
        // Called after the update lands (line ~669) so the issue row
        // exists. `set_by=ComicInfo` lets writers::set_external_id's
        // user-precedence rule skip rows where the user pinned a
        // different value — replacing the old `edited.contains(...)`
        // gates at this layer.
        // ComicInfo `<Count>` per-issue. The reconcile step computes
        // a per-series MAX over this column to refresh
        // `series.total_issues` and derive `status`.
        am.comicinfo_count = Set(info.count);
        am.updated_at = Set(now);
        // Only invalidate thumbnails when the file's bytes actually changed.
        // Force scans hit this branch on size+mtime-equal files too; those
        // have identical pages, so re-thumbing would be pure waste.
        if content_changed {
            am.thumbnails_generated_at = Set(None);
            am.thumbnail_version = Set(0);
            am.thumbnails_error = Set(None);
        }
        // Thumbnails live under the stable `row_id` directory so they
        // survive content-hash drift (retags don't change which row the
        // thumbs belong to). Changed bytes wipe ALL on-disk artifacts —
        // the per-issue strip subtree AND the top-level cover/`@sm`
        // files — because every generator is skip-if-file-exists:
        // clearing the stamps above re-enqueues the work, but a
        // surviving file makes the regeneration a no-op and the old art
        // serves forever (the cover half of this was the archive-edit
        // staleness bug; external retags hit the same path). Best-effort
        // + `spawn_blocking` so the async ingest path doesn't stall on
        // slow / network-mounted data dirs.
        //
        // Drop any cached open handle BEFORE the wipe: it still points at
        // the old inode (or a stale central directory), so a cover or page
        // request in between would rebuild the just-wiped art from the
        // replaced bytes, and the skip-if-exists generators would keep it.
        // The page server and the page-hash capture read through it too.
        if content_changed {
            state.zip_lru.invalidate(&row_id);
            let data_dir = state.cfg().data_path.clone();
            let issue_id_owned = row_id.clone();
            let _ = tokio::task::spawn_blocking(move || {
                crate::library::thumbnails::wipe_issue_thumbs(&data_dir, &issue_id_owned);
            })
            .await;
        }
        let updated = am.update(db).await?;
        if let Some(old_series) = left_series {
            crate::library::series_rating::recompute_series_age_rating(db, old_series).await?;
        }

        // New bytes under a stable issue id — a retag, a sidecar
        // rewrite, an archive edit's follow-up rescan, or an external
        // replacement (re-downloaded release, another tool's re-pack).
        // Per-user anchors (markers, reading progress) must stay on the
        // pixels they were recorded on:
        //   1. anchors that carry a page hash (WP-6.2) are re-resolved to
        //      wherever that image now sits, so a reordered replacement
        //      keeps them on the right page;
        //   2. anchors without a hash, or whose image is gone, fall back
        //      to the ordinal guess — identity, or a truncation when the
        //      page count shrank (WP-1.2) — with `page-removed` /
        //      `page-drift` tags on markers so the change is visible.
        // The page hashes were read in the prepare phase, from the same
        // handle as the size, mtime and content hash this row records,
        // and only when some anchor had a hash to match
        // (`prepare_page_hashes`). If an anchor gained a hash after that
        // check (written between the phases), the file is read here, once,
        // and only if it is still the version this row records, the same
        // device and inode included (`reread_page_hashes`, no archive-work
        // permit: this connection is pinned by the transaction). The cached handle was dropped above.
        if content_changed && let Some(now_pages) = resolved_page_count.filter(|n| *n > 0) {
            use crate::reading::page_remap as remap;
            let prev = prev_page_count.filter(|p| *p > 0).unwrap_or(now_pages);
            let map = remap::PageMap::truncation(prev as usize, now_pages as usize);
            let new_hashes = if remap::issue_has_hashed_anchors(db, &row_id).await? {
                match page_hashes {
                    PreparedPageHashes::Read(hashes) => Some(hashes),
                    // A page read that failed: the ordinal map places the
                    // anchors, as it always has for an unreadable page.
                    PreparedPageHashes::ReadFailed => None,
                    PreparedPageHashes::NotNeeded => {
                        reread_page_hashes(state, lib, path, (size, mtime), identity).await
                    }
                }
            } else {
                None
            };
            let o = remap::reanchor_issue(
                db,
                &row_id,
                &map,
                new_hashes.as_deref(),
                remap::Authority::Hash,
            )
            .await?;
            if o.markers_moved + o.progress_moved + o.markers_drifted > 0 {
                tracing::info!(
                    issue_id = %row_id,
                    prev_page_count = prev,
                    page_count = now_pages,
                    markers_moved = o.markers_moved,
                    markers_orphaned = o.markers_orphaned,
                    markers_drifted = o.markers_drifted,
                    progress_moved = o.progress_moved,
                    resolved_by_hash = o.resolved_by_hash,
                    "scan: archive bytes changed; per-user anchors re-resolved"
                );
            }
        }
        remember_primary_issue_path(db, &row_id, &path_str).await?;
        // One barcode, one row: drop the echoes of a barcode the issue (or
        // the other sidecar) already holds under another source.
        let (gtin, metron_ids) = dedupe_barcodes(
            db,
            Some(&updated.id),
            info.gtin.as_deref(),
            metron_ids.as_ref(),
        )
        .await?;
        // Persist CV / Metron / GTIN from ComicInfo into external_ids.
        // User-pinned values (set_by='user') are skipped automatically.
        let skips = crate::metadata::writers::set_legacy_id_trio(
            db,
            "issue",
            &updated.id,
            info.comicvine_id,
            info.metron_id,
            gtin.as_deref(),
            crate::metadata::writers::SetBy::ComicInfo,
        )
        .await?;
        emit_external_id_skips(
            db,
            health,
            path,
            &updated.id,
            number_label.as_deref(),
            skips,
        )
        .await?;
        write_notes_gcd_id(db, &updated.id, info.gcd_id).await?;
        // metadata-providers-1.0 M8: MetronInfo's `<ID source="…">` list
        // carries IDs for any number of providers (GCD, Marvel, LoCG,
        // ISBN, etc.) — not just CV/Metron. Write each one so cross-
        // source matching downstream can short-circuit on a known ID
        // instead of running another search. The legacy trio above
        // already covered metron/comicvine but is restricted to
        // SetBy::ComicInfo; re-writing them under SetBy::MetronInfo
        // here is harmless (set_external_id is idempotent and the
        // user-precedence rule is symmetric across non-user set_by).
        if let Some(ids) = &metron_ids {
            let skips = write_metroninfo_external_ids(db, "issue", &updated.id, ids).await?;
            emit_external_id_skips(
                db,
                health,
                path,
                &updated.id,
                number_label.as_deref(),
                skips,
            )
            .await?;
        }
        // F-1: pass the just-updated model directly instead of re-fetching by id.
        super::metadata_rollup::replace_issue_metadata_from_model_skipping(
            db,
            &updated,
            &protected_junctions,
        )
        .await?;
        // Field provenance: this ingest re-derived every unpinned
        // metadata column from the file, so record file-level
        // attribution for the fields the sidecars carried and prune
        // file-sourced rows for fields the file no longer has. Both
        // writes are guarded — `user` pins and provider attributions
        // outrank a file re-ingest, so the post-writeback rescan
        // refreshes values without downgrading "ComicVine set this"
        // to "it was in the file".
        crate::metadata::writers::write_file_field_provenance(db, "issue", &row_id, &prov_pairs)
            .await?;
        crate::metadata::writers::delete_file_field_provenance(db, "issue", &row_id, &prov_absent)
            .await?;
        stats.files_updated += 1;
        let label = issue_label(info.title.as_deref(), number_label.as_deref(), &updated.id);
        let e = events
            .build(
                Category::Issue,
                Action::Updated,
                Severity::Info,
                format!("Updated issue {label}"),
            )
            .entity("issue", updated.id.clone(), Some(label))
            .detail(serde_json::json!({
                "series_id": series_id,
                "content_changed": content_changed,
                "file_path": path_str,
            }));
        events.push(e);
        settle_damage(db, &updated.id, damage, adopted, &page_crcs, path, health).await?;
    } else {
        // `hash` is the lazy fingerprint for a pending row, else the
        // content hash — `allocate_issue_id` owns the precedence.
        let issue_id = allocate_issue_id(db, &hash, &path_str).await?;
        let issue_slug = if let Some(set) = slug_set {
            crate::slug::allocate_issue_slug_in_set(
                set,
                number_raw.as_deref(),
                info.title.as_deref(),
                &issue_id,
            )
        } else {
            crate::slug::allocate_issue_slug(
                db,
                series_id,
                number_raw.as_deref(),
                info.title.as_deref(),
                &issue_id,
            )
            .await?
        };
        let am = IssueAM {
            id: Set(issue_id.clone()),
            library_id: Set(lib.id),
            series_id: Set(series_id),
            slug: Set(issue_slug),
            file_path: Set(path_str.clone()),
            file_size: Set(size),
            file_mtime: Set(mtime.fixed_offset()),
            state: Set(parse_state),
            content_hash: Set(hash),
            title: Set(info.title.clone()),
            sort_number: Set(sort_number),
            number_raw: Set(number_raw),
            // Same plausibility gate as the update path — resolved once
            // above the branch split, alongside its provenance flag.
            volume: Set(resolved_volume),
            year: Set(cover_year),
            month: Set(cover_month),
            day: Set(cover_day),
            summary: Set(info.summary.clone()),
            notes: Set(info.notes.clone()),
            language_code: Set(info.language_iso.clone()),
            format: Set(info.format.clone()),
            black_and_white: Set(info.black_and_white),
            manga: Set(info.manga.clone()),
            age_rating: Set(info.age_rating.clone()),
            page_count: Set(resolved_page_count),
            cover_page_index: Set(
                parsers::comicinfo::front_cover_page_index(&info.pages).unwrap_or(0)
            ),
            // Written by the cover thumbnail job from the image it encodes.
            cover_tone: Set(None),
            pages: Set(pages_json),
            comic_info_raw: Set(comic_info_raw),
            alternate_series: Set(info.alternate_series.clone()),
            story_arc: Set(info.story_arc.clone()),
            story_arc_number: Set(info.story_arc_number.clone()),
            characters: Set(info.characters.clone()),
            teams: Set(info.teams.clone()),
            locations: Set(info.locations.clone()),
            tags: Set(info.tags.clone()),
            genre: Set(info.genre.clone()),
            writer: Set(info.writer.clone()),
            penciller: Set(info.penciller.clone()),
            inker: Set(info.inker.clone()),
            colorist: Set(info.colorist.clone()),
            letterer: Set(info.letterer.clone()),
            cover_artist: Set(info.cover_artist.clone()),
            editor: Set(info.editor.clone()),
            translator: Set(info.translator.clone()),
            publisher: Set(info.publisher.clone().or(series_publisher)),
            imprint: Set(info.imprint.clone()),
            scan_information: Set(info.scan_information.clone()),
            community_rating: Set(info.community_rating),
            review: Set(info.review.clone()),
            web_url: Set(info.web.clone()),
            // CV / Metron / GTIN persist via writers::set_legacy_id_trio
            // after the insert lands (a few lines down) — those live
            // in the external_ids table now.
            deck: Set(None),
            store_date: Set(None),
            foc_date: Set(None),
            price: Set(None),
            sku: Set(None),
            staff_rating: Set(None),
            aliases: Set(serde_json::json!([])),
            last_metadata_sync_at: Set(None),
            created_at: Set(now),
            updated_at: Set(now),
            removed_at: Set(None),
            removal_confirmed_at: Set(None),
            superseded_by: Set(None),
            special_type: Set(special_type),
            metroninfo_present: Set(Some(metroninfo_present)),
            hash_algorithm: Set(if hash_pending {
                HASH_ALGORITHM_PENDING
            } else {
                HASH_ALGORITHM_BLAKE3
            }),
            // M1: post-scan thumbs worker stamps these on success.
            thumbnails_generated_at: Set(None),
            thumbnail_version: Set(0),
            thumbnails_error: Set(None),
            additional_links: Set(serde_json::json!([])),
            // ComicInfo `<Count>` — see the update path above for why
            // we capture this per-issue.
            comicinfo_count: Set(info.count),
            // Archive rewrite bookkeeping — set by the sidecar / edit
            // workers (M3+ of metadata-sidecar-writeback-1.0 and M2+
            // of archive-rewrite-1.0). NULL for issues Folio has never
            // rewritten the bytes of.
            last_rewrite_at: Set(None),
            last_rewrite_kind: Set(None),
            last_sidecar_rewrite_at: Set(None),
            metron_info_raw: Set(metron_info_raw),
            // A freshly-scanned issue is never pre-accepted (B4); the operator
            // sets this later from the worklist.
            metadata_review_accepted_at: Set(None),
            metadata_review_accepted_by: Set(None),
        };
        let inserted = am.insert(db).await?;
        remember_primary_issue_path(db, &issue_id, &path_str).await?;
        // A fresh row holds no ids yet; only the two sidecars can echo
        // each other's barcode.
        let (gtin, metron_ids) =
            dedupe_barcodes(db, None, info.gtin.as_deref(), metron_ids.as_ref()).await?;
        let skips = crate::metadata::writers::set_legacy_id_trio(
            db,
            "issue",
            &inserted.id,
            info.comicvine_id,
            info.metron_id,
            gtin.as_deref(),
            crate::metadata::writers::SetBy::ComicInfo,
        )
        .await?;
        write_notes_gcd_id(db, &inserted.id, info.gcd_id).await?;
        emit_external_id_skips(
            db,
            health,
            path,
            &inserted.id,
            number_label.as_deref(),
            skips,
        )
        .await?;
        // metadata-providers-1.0 M8 — see the matching block on the
        // update path above for the cross-source-IDs rationale.
        if let Some(ids) = &metron_ids {
            let skips = write_metroninfo_external_ids(db, "issue", &inserted.id, ids).await?;
            emit_external_id_skips(
                db,
                health,
                path,
                &inserted.id,
                number_label.as_deref(),
                skips,
            )
            .await?;
        }
        // F-1: pass the just-inserted model directly instead of re-fetching by id.
        super::metadata_rollup::replace_issue_metadata_from_model(db, &inserted).await?;
        // Field provenance for the fresh row — no pins can exist yet,
        // and nothing to prune. (The guarded writer is still the right
        // entry point: a content-hash dedupe race could resurface an
        // old row's provenance under this id.)
        crate::metadata::writers::write_file_field_provenance(
            db,
            "issue",
            &inserted.id,
            &prov_pairs,
        )
        .await?;
        stats.files_added += 1;
        if hash_pending {
            stats.files_hash_deferred += 1;
        }
        let label = issue_label(info.title.as_deref(), number_label.as_deref(), &inserted.id);
        let e = events
            .build(
                Category::Issue,
                Action::Added,
                Severity::Info,
                format!("Added issue {label}"),
            )
            .entity("issue", inserted.id.clone(), Some(label))
            .detail(serde_json::json!({
                "series_id": series_id,
                "file_path": path_str,
            }));
        events.push(e);
        settle_damage(db, &inserted.id, damage, false, &page_crcs, path, health).await?;
    }

    Ok(())
}

/// Human-friendly one-line label for an issue event: the title if the
/// archive carried one, else `#<number>`, else the synthesized issue id.
fn issue_label(title: Option<&str>, number_raw: Option<&str>, issue_id: &str) -> String {
    match (title, number_raw) {
        (Some(t), _) if !t.trim().is_empty() => t.trim().to_owned(),
        (_, Some(n)) if !n.trim().is_empty() => format!("#{}", n.trim()),
        _ => issue_id.to_owned(),
    }
}

/// Pick the primary key for a brand-new issue row — the **one** id
/// allocator for scanner inserts. Precedence:
///
/// 1. **Pending** (first-import lazy-hash mode, WP-3.2): `candidate` is the
///    [`lazy_fingerprint`] placeholder — the full-file hash hasn't run.
/// 2. **Settled**: `candidate` is the BLAKE3 content hash, the default
///    stable id (spec §5.1.2).
/// 3. **Collision** (either case): `blake3(path)`, see below.
///
/// Callers pass whichever of (1)/(2) `content_hash` holds for the row. When that id is already taken — the
/// same bytes live in another library (WP-3.3: dedupe is library-scoped),
/// a second copy in a `dedupe_by_content = false` library, or a retagged
/// row whose historical id equals this file's hash — fall back to the
/// spec's path-derived id, `blake3(path)`. The per-path lookup finds the
/// row on every later scan, so the fallback id is as stable as the
/// content-derived one.
async fn allocate_issue_id<C: ConnectionTrait>(
    db: &C,
    candidate: &str,
    path_str: &str,
) -> anyhow::Result<String> {
    let taken = IssueEntity::find_by_id(candidate.to_owned())
        .select_only()
        .column(issue::Column::Id)
        .into_tuple::<String>()
        .one(db)
        .await?
        .is_some();
    if taken {
        Ok(blake3::hash(path_str.as_bytes()).to_hex().to_string())
    } else {
        Ok(candidate.to_owned())
    }
}

async fn remember_moved_issue_path<C: ConnectionTrait>(
    db: &C,
    issue_id: &str,
    old_path: &str,
    new_path: &str,
) -> anyhow::Result<()> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        r"INSERT INTO issue_paths (issue_id, file_path, is_primary, missing_at)
            VALUES ($1, $2, false, NOW())
            ON CONFLICT (file_path) DO UPDATE
            SET issue_id = EXCLUDED.issue_id,
                is_primary = false,
                missing_at = COALESCE(issue_paths.missing_at, NOW())",
        [issue_id.into(), old_path.into()],
    ))
    .await?;
    remember_primary_issue_path(db, issue_id, new_path).await
}

async fn remember_primary_issue_path<C: ConnectionTrait>(
    db: &C,
    issue_id: &str,
    file_path: &str,
) -> anyhow::Result<()> {
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        r"UPDATE issue_paths
            SET is_primary = false
            WHERE issue_id = $1 AND file_path <> $2",
        [issue_id.into(), file_path.into()],
    ))
    .await?;
    db.execute_raw(Statement::from_sql_and_values(
        db.get_database_backend(),
        r"INSERT INTO issue_paths (issue_id, file_path, is_primary, missing_at)
            VALUES ($1, $2, true, NULL)
            ON CONFLICT (file_path) DO UPDATE
            SET issue_id = EXCLUDED.issue_id,
                is_primary = true,
                missing_at = NULL",
        [issue_id.into(), file_path.into()],
    ))
    .await?;
    Ok(())
}

/// `issues.hash_algorithm` for a row whose `content_hash` is the BLAKE3 of
/// the file bytes (spec §14.2).
pub const HASH_ALGORITHM_BLAKE3: i16 = 1;
/// `issues.hash_algorithm` for a row ingested in first-import lazy-hash
/// mode (WP-3.2): `content_hash` is still the [`lazy_fingerprint`]
/// placeholder and the `hash_backfill` job owes it a real BLAKE3.
pub const HASH_ALGORITHM_PENDING: i16 = 0;

/// Whether new files in this library skip the full-file hash at ingest:
/// the per-library opt-in is on and the library has never completed a
/// full scan (the "first import"). Once `last_scan_at` is stamped, new
/// files hash inline again so move / duplicate detection works at ingest.
pub fn lazy_hash_eligible(lib: &library::Model) -> bool {
    lib.trust_fingerprint_on_first_import && lib.last_scan_at.is_none()
}

/// Path identity for a lazily-ingested file (spec §5.1.2's `blake3(path)`
/// option), salted with the size+mtime fingerprint so a different file
/// that later lands on the same path during an unfinished first import
/// can't collide with a row that moved away. Domain-separated from
/// content hashes; same 64-hex shape so every id consumer is unaffected.
pub fn lazy_fingerprint(path: &str, size: i64, mtime: chrono::DateTime<chrono::Utc>) -> String {
    let mut h = blake3::Hasher::new();
    h.update(b"folio:lazy-fingerprint:v1\0");
    h.update(path.as_bytes());
    h.update(b"\0");
    h.update(&size.to_le_bytes());
    h.update(&mtime.timestamp_micros().to_le_bytes());
    h.finalize().to_hex().to_string()
}

pub fn file_fingerprint(path: &Path) -> anyhow::Result<(i64, chrono::DateTime<chrono::Utc>)> {
    fingerprint_of(&std::fs::metadata(path)?)
}

/// [`file_fingerprint`] of an already-open file (`fstat` on the handle).
pub fn open_file_fingerprint(
    f: &std::fs::File,
) -> anyhow::Result<(i64, chrono::DateTime<chrono::Utc>)> {
    fingerprint_of(&f.metadata()?)
}

/// A file's size and modification time as the scanner stores them.
type Fingerprint = (i64, chrono::DateTime<chrono::Utc>);
/// `(device, inode)` of an open file.
type FileIdentity = (u64, u64);

fn fingerprint_of(meta: &std::fs::Metadata) -> anyhow::Result<Fingerprint> {
    let mtime: chrono::DateTime<chrono::Utc> = truncate_to_micros(meta.modified()?.into());
    Ok((meta.len() as i64, mtime))
}

pub fn row_matches_file(
    row: &issue::Model,
    size: i64,
    mtime: chrono::DateTime<chrono::Utc>,
) -> bool {
    row.file_size == size && row.file_mtime.to_utc() == mtime
}

pub fn row_metadata_is_current(
    row: &issue::Model,
    size: i64,
    mtime: chrono::DateTime<chrono::Utc>,
) -> bool {
    row_matches_file(row, size, mtime) && !row_needs_comicinfo_count_backfill(row)
}

fn row_needs_comicinfo_count_backfill(row: &issue::Model) -> bool {
    if row.comicinfo_count.is_some() {
        return false;
    }
    if row.comic_info_raw.is_null() {
        // Missing raw XML means the row predates the richer parser state; do
        // one metadata refresh so future fast paths can trust the row.
        return true;
    }
    row.comic_info_raw
        .get("count")
        .is_some_and(|v| !v.is_null())
        || row
            .comic_info_raw
            .get("Count")
            .is_some_and(|v| !v.is_null())
}

fn parse_archive_with(
    source: archive::ArchiveFile,
    mode: ParseMode,
    limits: ArchiveLimits,
) -> ArchiveOutcome {
    parse_archive_timed_with(source, mode, limits, false).0
}

fn parse_archive_timed(
    source: archive::ArchiveFile,
    limits: ArchiveLimits,
    verify_dims: bool,
) -> (ArchiveOutcome, ArchiveTiming, ArchiveDiagnostics) {
    parse_archive_timed_with(source, ParseMode::FullIngest, limits, verify_dims)
}

/// `verify_dims`: the caller knows the file's bytes changed since the last
/// ingest (page edit, external retag). ComicInfo's `<Pages>` block is
/// preserved verbatim across page rewrites, so its declared
/// width/height/DoublePage may describe the *old* pixels — force the
/// dimension probe and let it correct stale entries instead of only
/// backfilling missing ones.
fn parse_archive_timed_with(
    source: archive::ArchiveFile,
    mode: ParseMode,
    limits: ArchiveLimits,
    verify_dims: bool,
) -> (ArchiveOutcome, ArchiveTiming, ArchiveDiagnostics) {
    let parse_started = Instant::now();
    let mut timing = ArchiveTiming::default();
    let mut archive = match archive::open_file(source, limits) {
        Ok(c) => c,
        Err(ArchiveError::Encrypted) => {
            return (
                ArchiveOutcome::Encrypted,
                timing,
                ArchiveDiagnostics::default(),
            );
        }
        Err(ArchiveError::Io(s)) => {
            return (
                ArchiveOutcome::Unreadable(s),
                timing,
                ArchiveDiagnostics::default(),
            );
        }
        Err(other) => {
            let outcome = match other.safety_check() {
                Some(check) => ArchiveOutcome::Refused {
                    check,
                    error: other.to_string(),
                },
                None => ArchiveOutcome::MalformedArchive(other.to_string()),
            };
            return (outcome, timing, ArchiveDiagnostics::default());
        }
    };

    // Capture archive-crate diagnostics now while the box is in
    // scope — these signals describe what `open()` had to do to make
    // the file readable, independent of any later ComicInfo parsing
    // outcome. Cloned to detach from the archive's borrow.
    let diagnostics = ArchiveDiagnostics {
        recovery: archive.recovery_used(),
        skipped: archive.entries_skipped().to_vec(),
        total_entries: (archive.entries().len() + archive.entries_skipped().len()) as u32,
        page_crcs: archive
            .pages()
            .iter()
            .map(|e| (e.name.clone(), archive.entry_crc32(&e.name)))
            .collect(),
    };

    // Count image entries in the archive so missing/partial ComicInfo page
    // metadata can be synthesized without trusting ComicInfo PageCount.
    let actual_pages = archive.pages().len() as u32;

    // ComicInfo (primary) — its absence isn't fatal; we'll fall back to
    // filename inference and MetronInfo if present.
    // Both sidecars are read through `read_sidecar_entry`, which applies
    // the parser's 1 MiB cap before the bytes are loaded (audit ARC-10).
    let info_result = if archive.find("ComicInfo.xml").is_some() {
        match read_sidecar_entry(
            archive.as_mut(),
            "ComicInfo.xml",
            parsers::comicinfo::MAX_INPUT_BYTES,
        ) {
            Ok(bytes) => match parsers::comicinfo::parse(&bytes) {
                Ok(info) => Some(Ok(info)),
                Err(e) => Some(Err(format!("ComicInfo.xml parse: {e}"))),
            },
            Err(SidecarReadError::TooLarge(e)) => Some(Err(format!("ComicInfo.xml parse: {e}"))),
            Err(SidecarReadError::Read(e)) => Some(Err(format!("ComicInfo.xml read: {e}"))),
        }
    } else {
        None
    };

    // MetronInfo (sidecar) — best-effort: an oversized or unreadable one
    // is ignored, as a parse failure always was.
    let metron = if archive.find("MetronInfo.xml").is_some() {
        read_sidecar_entry(
            archive.as_mut(),
            "MetronInfo.xml",
            parsers::metroninfo::MAX_INPUT_BYTES,
        )
        .ok()
        .and_then(|bytes| parsers::metroninfo::parse(&bytes).ok())
    } else {
        None
    };

    let should_probe = mode.probe_dimensions()
        && match &info_result {
            // Changed bytes force a probe even when the metadata looks
            // complete — complete-but-stale is exactly the failure mode.
            Some(Ok(info)) => {
                (verify_dims && actual_pages > 0)
                    || comicinfo_needs_dimension_probe(info, actual_pages)
            }
            Some(Err(_)) => false,
            None => actual_pages > 0,
        };
    // Full ingestion probes page dimensions only when metadata lacks enough
    // per-page width/height/spread data. Many well-tagged ComicInfo files
    // already carry this, and re-reading every page prefix dominates warm
    // forced scans for no user-visible gain.
    let probed_dims = if should_probe {
        let probe_started = Instant::now();
        let dims = probe_page_dimensions(&mut *archive);
        timing.page_probe_ms = probe_started.elapsed().as_millis() as u64;
        dims
    } else {
        Vec::new()
    };
    timing.archive_parse_ms = parse_started
        .elapsed()
        .as_millis()
        .saturating_sub(timing.page_probe_ms as u128) as u64;

    let outcome = match info_result {
        Some(Ok(mut info)) => {
            if should_probe {
                apply_dimension_probe(&mut info, &probed_dims, actual_pages, verify_dims);
            }
            ArchiveOutcome::Ok {
                info,
                metron,
                actual_pages,
            }
        }
        Some(Err(e)) => ArchiveOutcome::Malformed(e),
        None if metron.is_some() => {
            let mut info = ComicInfo::default();
            if should_probe {
                apply_dimension_probe(&mut info, &probed_dims, actual_pages, verify_dims);
            }
            ArchiveOutcome::Ok {
                info,
                metron,
                actual_pages,
            }
        }
        None => {
            let mut info = ComicInfo::default();
            if should_probe {
                apply_dimension_probe(&mut info, &probed_dims, actual_pages, verify_dims);
            }
            ArchiveOutcome::MissingComicInfo { info, actual_pages }
        }
    };
    (outcome, timing, diagnostics)
}

fn comicinfo_needs_dimension_probe(info: &ComicInfo, actual_pages: u32) -> bool {
    if actual_pages == 0 {
        return false;
    }
    if info.pages.is_empty() {
        return true;
    }
    if (info.pages.len() as u32) < actual_pages {
        return true;
    }
    info.pages.iter().any(|page| {
        page.image_width.is_none() || page.image_height.is_none() || page.double_page.is_none()
    })
}

/// Aspect-ratio threshold above which a page is treated as a double-page
/// spread when the publisher didn't declare it. Validated against the
/// Geiger 004 fixture (singles ≈ 0.65, spreads ≈ 1.30); 1.2 catches every
/// real spread we've measured (US-comic, manga, A-series European) while
/// excluding occasional landscape singles. Shared with the cover
/// thumbnail's wraparound crop so "this page is a spread" means the same
/// thing to the scanner, the cover pipeline and the reader.
const SPREAD_INFER_ASPECT: f32 = crate::library::thumbnails::SPREAD_ASPECT_RATIO;
const DIMENSION_PROBE_BYTES: usize = 256 * 1024;

/// Read each archive page just far enough to get its pixel dimensions.
/// Returns one entry per page in the archive's natural sort order; `None`
/// for pages we couldn't read or couldn't decode.
fn probe_page_dimensions(archive: &mut dyn archive::ComicArchive) -> Vec<Option<(u32, u32)>> {
    // Collect names first so we don't hold an immutable borrow on the
    // archive (`pages()` returns &ArchiveEntry refs) while also calling
    // the &mut method `read_entry_prefix`.
    let names: Vec<String> = archive.pages().iter().map(|e| e.name.clone()).collect();
    names
        .iter()
        .map(|name| {
            let bytes = archive
                .read_entry_prefix(name, DIMENSION_PROBE_BYTES)
                .ok()?;
            image_dimensions_from_prefix(&bytes)
        })
        .collect()
}

fn image_dimensions_from_prefix(bytes: &[u8]) -> Option<(u32, u32)> {
    let dims = png_dimensions(bytes)
        .or_else(|| gif_dimensions(bytes))
        .or_else(|| webp_dimensions(bytes))
        .or_else(|| jpeg_dimensions(bytes))?;
    // Report *displayed* dimensions: browsers render with
    // `image-orientation: from-image`, so an EXIF orientation of 5..=8
    // (the transposed family) swaps the visible axes. These dims feed
    // `double_page` inference and the reader's layout reservation, both
    // of which must match what the user actually sees.
    match crate::util::image_decode::jpeg_exif_orientation(bytes) {
        Some(5..=8) => Some((dims.1, dims.0)),
        _ => Some(dims),
    }
}

fn png_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    const SIG: &[u8; 8] = b"\x89PNG\r\n\x1a\n";
    if bytes.len() < 24 || &bytes[..8] != SIG || &bytes[12..16] != b"IHDR" {
        return None;
    }
    let w = u32::from_be_bytes(bytes[16..20].try_into().ok()?);
    let h = u32::from_be_bytes(bytes[20..24].try_into().ok()?);
    Some((w, h))
}

fn gif_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 10 || !(bytes.starts_with(b"GIF87a") || bytes.starts_with(b"GIF89a")) {
        return None;
    }
    let w = u16::from_le_bytes(bytes[6..8].try_into().ok()?) as u32;
    let h = u16::from_le_bytes(bytes[8..10].try_into().ok()?) as u32;
    Some((w, h))
}

fn webp_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 30 || &bytes[0..4] != b"RIFF" || &bytes[8..12] != b"WEBP" {
        return None;
    }
    let fourcc = &bytes[12..16];
    match fourcc {
        b"VP8X" if bytes.len() >= 30 => {
            let w = 1 + u32::from_le_bytes([bytes[24], bytes[25], bytes[26], 0]);
            let h = 1 + u32::from_le_bytes([bytes[27], bytes[28], bytes[29], 0]);
            Some((w, h))
        }
        b"VP8L" if bytes.len() >= 25 && bytes[20] == 0x2f => {
            let b0 = bytes[21] as u32;
            let b1 = bytes[22] as u32;
            let b2 = bytes[23] as u32;
            let b3 = bytes[24] as u32;
            let w = 1 + (((b1 & 0x3f) << 8) | b0);
            let h = 1 + ((b3 << 6) | (b2 << 2) | ((b1 & 0xc0) >> 6));
            Some((w, h))
        }
        b"VP8 " if bytes.len() >= 30 => {
            let start = 20;
            if bytes[start + 3..start + 6] != [0x9d, 0x01, 0x2a] {
                return None;
            }
            let w = u16::from_le_bytes(bytes[start + 6..start + 8].try_into().ok()?) as u32;
            let h = u16::from_le_bytes(bytes[start + 8..start + 10].try_into().ok()?) as u32;
            Some((w & 0x3fff, h & 0x3fff))
        }
        _ => None,
    }
}

fn jpeg_dimensions(bytes: &[u8]) -> Option<(u32, u32)> {
    if bytes.len() < 4 || bytes[0] != 0xff || bytes[1] != 0xd8 {
        return None;
    }
    let mut i = 2usize;
    while i + 3 < bytes.len() {
        while i < bytes.len() && bytes[i] == 0xff {
            i += 1;
        }
        if i >= bytes.len() {
            return None;
        }
        let marker = bytes[i];
        i += 1;
        if marker == 0xd9 || marker == 0xda {
            return None;
        }
        if i + 2 > bytes.len() {
            return None;
        }
        let len = u16::from_be_bytes(bytes[i..i + 2].try_into().ok()?) as usize;
        if len < 2 || i + len > bytes.len() {
            return None;
        }
        let is_sof = matches!(
            marker,
            0xc0 | 0xc1
                | 0xc2
                | 0xc3
                | 0xc5
                | 0xc6
                | 0xc7
                | 0xc9
                | 0xca
                | 0xcb
                | 0xcd
                | 0xce
                | 0xcf
        );
        if is_sof {
            if len < 7 {
                return None;
            }
            let h = u16::from_be_bytes(bytes[i + 3..i + 5].try_into().ok()?) as u32;
            let w = u16::from_be_bytes(bytes[i + 5..i + 7].try_into().ok()?) as u32;
            return Some((w, h));
        }
        i += len;
    }
    None
}

/// Merge probed dimensions into `info.pages`. When `info.pages` already has
/// entries (from ComicInfo), backfill missing width/height and infer
/// `double_page` for entries where the publisher left it null. When pages
/// are empty (no ComicInfo, no MetronInfo), synthesize one entry per
/// archive page so the reader gets per-page metadata to iterate.
///
/// `correct_stale`: the file's bytes changed since the last ingest (page
/// edit / external retag), so a declared width/height that disagrees with
/// the probe describes pixels that no longer exist — overwrite it and
/// re-derive `double_page` from the real aspect (a rotated page flips
/// portrait<->landscape; the reader's strip and spread layout key off
/// this). Entries whose declared dims match the probe keep their declared
/// `double_page`, preserving deliberate publisher flags.
fn apply_dimension_probe(
    info: &mut ComicInfo,
    probed: &[Option<(u32, u32)>],
    actual_pages: u32,
    correct_stale: bool,
) {
    if info.pages.is_empty() {
        // Synthesize. Grow to the archive's actual page count even when
        // some probes failed — a missing dim is a soft error (decoder
        // didn't recognize the format), not a missing page.
        let n = actual_pages as usize;
        info.pages = (0..n)
            .map(|i| {
                let dim = probed.get(i).copied().flatten();
                page_from_probe(i, dim)
            })
            .collect();
        return;
    }
    // Augment existing ComicInfo pages by `image` index (NOT positional).
    for page in info.pages.iter_mut() {
        let idx = page.image;
        if idx < 0 {
            continue;
        }
        let Some(dim) = probed.get(idx as usize).copied().flatten() else {
            continue;
        };
        let declared_matches =
            page.image_width == Some(dim.0 as i32) && page.image_height == Some(dim.1 as i32);
        if correct_stale && !declared_matches {
            page.image_width = Some(dim.0 as i32);
            page.image_height = Some(dim.1 as i32);
            if let Some(infer) = infer_double_page(dim) {
                page.double_page = Some(infer);
                page.double_page_inferred = if infer { Some(true) } else { None };
            }
            continue;
        }
        if page.image_width.is_none() {
            page.image_width = Some(dim.0 as i32);
        }
        if page.image_height.is_none() {
            page.image_height = Some(dim.1 as i32);
        }
        if page.double_page.is_none()
            && let Some(infer) = infer_double_page(dim)
        {
            page.double_page = Some(infer);
            // Only flag as inferred when we POSITIVELY identified a spread.
            // Inferred-`false` is the boring no-news case and matches the
            // synthesize-from-probe path (`page_from_probe`) — keeps the
            // flag's meaning unambiguous: "we made up a yes".
            if infer {
                page.double_page_inferred = Some(true);
            }
        }
    }
}

fn page_from_probe(image: usize, dim: Option<(u32, u32)>) -> PageInfo {
    let (w, h) = match dim {
        Some(d) => (Some(d.0 as i32), Some(d.1 as i32)),
        None => (None, None),
    };
    let inferred_double = dim.and_then(infer_double_page);
    PageInfo {
        image: image as i32,
        kind: None,
        double_page: inferred_double,
        image_size: None,
        key: None,
        bookmark: None,
        image_width: w,
        image_height: h,
        // Only mark as inferred when we actually got a yes — null and
        // false both leave this None.
        double_page_inferred: if inferred_double == Some(true) {
            Some(true)
        } else {
            None
        },
    }
}

fn infer_double_page(dim: (u32, u32)) -> Option<bool> {
    let (w, h) = dim;
    if h == 0 {
        return None;
    }
    let ratio = w as f32 / h as f32;
    Some(ratio >= SPREAD_INFER_ASPECT)
}

/// Apply MetronInfo's stronger metadata over the ComicInfo defaults
/// (spec §4.4 + §6.8 — MetronInfo wins where both populate the same field).
///
/// Returns the [`MetadataField::key`] set MetronInfo actually won, so the
/// ingest can attribute each field's `field_provenance` row to the file
/// that contributed the value (`metroninfo` vs `comicinfo`). Fields with
/// no provenance slot (`series`, `number`, `gtin` — the latter rides the
/// `external_ids` channel) merge without recording.
fn merge_metron_into_comicinfo(
    info: &mut ComicInfo,
    m: &MetronInfo,
) -> std::collections::HashSet<String> {
    use crate::metadata::MetadataField as F;
    let mut won: std::collections::HashSet<String> = std::collections::HashSet::new();
    if m.title.is_some() {
        info.title = m.title.clone();
        won.insert(F::Title.key());
    }
    if m.series.is_some() {
        info.series = m.series.clone();
    }
    if m.publisher.is_some() {
        info.publisher = m.publisher.clone();
        won.insert(F::Publisher.key());
    }
    if m.imprint.is_some() {
        info.imprint = m.imprint.clone();
        won.insert(F::Imprint.key());
    }
    if m.number.is_some() {
        info.number = m.number.clone();
    }
    // Gate MetronInfo's `<volume>` through the same plausibility
    // filter — newer schema, same potential for tooling pollution.
    if let Some(v) = m.volume
        && filename::plausible_volume(v, m.year)
    {
        info.volume = Some(v);
        won.insert(F::Volume.key());
    }
    // Cover date. The schema's `<CoverDate>` is a full `xs:date`, so a
    // month-granular date (the norm: ComicInfo `<Year>/<Month>` with no
    // `<Day>`, Metron and ComicVine dating every issue on the 1st) is
    // written as the 1st. When both files name the same month and
    // ComicInfo has no day, a MetronInfo day of `1` is that convention,
    // not a correction, so ComicInfo's undeclared day stands and a rescan
    // of a Folio-rewritten archive changes nothing.
    let same_year = m.year.is_some() && info.year == m.year;
    // A year-only ComicInfo beside `YYYY-01-01`: the month is the
    // convention too, so both stay undeclared.
    let month_is_convention =
        same_year && info.month.is_none() && m.month == Some(1) && m.day.is_none_or(|d| d == 1);
    let same_month = same_year && info.month == m.month;
    if m.year.is_some() {
        info.year = m.year;
        won.insert(F::CoverDate.key());
    }
    if m.month.is_some() && !month_is_convention {
        info.month = m.month;
        won.insert(F::CoverDate.key());
    }
    if m.day.is_some()
        && !((same_month || month_is_convention) && m.day == Some(1) && info.day.is_none())
    {
        info.day = m.day;
        won.insert(F::CoverDate.key());
    }
    if m.summary.is_some() {
        info.summary = m.summary.clone();
        won.insert(F::Description.key());
    }
    if m.notes.is_some() {
        info.notes = m.notes.clone();
        won.insert(F::Notes.key());
    }
    // Age rating. MetronInfo's `ageRatingType` is coarser than ComicInfo's
    // vocabulary (`Mature 17+` is written as `Mature`); when ComicInfo's
    // value maps onto the same schema rating the two agree and the finer
    // ComicInfo spelling stands. A different rating still wins.
    if let Some(mr) = m.age_rating.as_deref() {
        let agrees = info
            .age_rating
            .as_deref()
            .and_then(parsers::metroninfo::metron_age_rating)
            .is_some_and(|ci| {
                parsers::metroninfo::metron_age_rating(mr).is_some_and(|mi| mi == ci)
            });
        if !agrees {
            info.age_rating = m.age_rating.clone();
            won.insert(F::AgeRating.key());
        }
    }
    if m.language.is_some() {
        info.language_iso = m.language.clone();
        won.insert(F::LanguageCode.key());
    }
    if m.manga.is_some() {
        info.manga = m.manga.clone();
        won.insert(F::Manga.key());
    }
    if m.gtin.is_some() {
        info.gtin = m.gtin.clone();
    }
    // Schema v1.2 slots ComicInfo also has (audit 2026-11 WP A4). The
    // ISBN / UPC of `<GTIN>` ride `m.ids` into `external_ids`.
    if let Some(url) = m.web_url().filter(|u| !u.trim().is_empty()) {
        info.web = Some(url.to_owned());
    }
    // `<Series><Format>` describes the run; it fills an issue with no
    // `<Format>` of its own, except `Single Issue` — the default shape of
    // a periodical, which `metron_series_type_format` also leaves blank.
    if info.format.as_deref().is_none_or(|f| f.trim().is_empty())
        && let Some(f) = m.series_format.as_deref().filter(|f| *f != "Single Issue")
    {
        info.format = Some(f.to_owned());
        won.insert(F::Format.key());
    }

    // MetronInfo carries structured list fields (`<Team>`, `<Character>`,
    // …); ComicInfo collapses them to a single `<Teams>…</Teams>` CSV. A
    // name like "Capes, Inc." is ambiguous under any `,`-split. When
    // MetronInfo is present we trust its boundaries and feed them
    // through the same smart joiner the sidecar composer uses — `; `
    // when any name contains a comma, else `, ` — so the rollup's
    // `split_csv` (which splits on both) recovers the correct list.
    if !m.teams.is_empty() {
        info.teams = Some(join_csv_unambiguous(&m.teams));
        won.insert(F::Teams.key());
    }
    if !m.characters.is_empty() {
        info.characters = Some(join_csv_unambiguous(&m.characters));
        won.insert(F::Characters.key());
    }
    if !m.locations.is_empty() {
        info.locations = Some(join_csv_unambiguous(&m.locations));
        won.insert(F::Locations.key());
    }
    if !m.tags.is_empty() {
        info.tags = Some(join_csv_unambiguous(&m.tags));
        won.insert(F::Tags.key());
    }
    if !m.genres.is_empty() {
        info.genre = Some(join_csv_unambiguous(&m.genres));
        won.insert(F::Genres.key());
    }
    if !m.story_arcs.is_empty() {
        info.story_arc = Some(join_csv_unambiguous(&m.story_arcs));
        won.insert(F::StoryArcs.key());
    }

    // Role-tagged credits collapse into ComicInfo's flat strings. Any
    // role Metron carries marks the whole `credits` field Metron-won —
    // provenance is per-field, not per-role.
    if let Some(w) = m.writer() {
        info.writer = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.penciller() {
        info.penciller = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.inker() {
        info.inker = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.colorist() {
        info.colorist = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.letterer() {
        info.letterer = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.cover_artist() {
        info.cover_artist = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.editor() {
        info.editor = Some(w);
        won.insert(F::Credits.key());
    }
    if let Some(w) = m.translator() {
        info.translator = Some(w);
        won.insert(F::Credits.key());
    }
    won
}

/// The fields where filename / folder inference backstops the sidecar
/// XML: whether each resolved to a value, and whether that value came
/// from the XML (`comicinfo` / `metroninfo`) or from inference
/// (`scanner_inference`).
#[derive(Clone, Copy, Debug)]
struct FileInferred {
    volume_present: bool,
    volume_from_file: bool,
    publisher_present: bool,
    publisher_from_file: bool,
    cover_date_present: bool,
    cover_date_from_file: bool,
}

/// The `field_provenance` consequences of one parsed archive: which
/// `(field, set_by)` rows this ingest establishes, and which fields the
/// sidecar XML no longer carries (candidates for the guarded prune).
///
/// Scope notes:
/// - Only fields with a [`MetadataField`] slot appear — `black_and_white`,
///   `alternate_series`, `sort_number` have no provenance vocabulary
///   (same holes as the PATCH handler's
///   `patch_field_key_to_metadata_field`). `Number` and `WebUrl` have a
///   slot but no file-tier row: `number_raw` may come from the filename
///   and `<Web>` is bookkeeping, so neither is attributed to the file;
///   their provider rows (sidecar apply, audit 2026-11 N-M8) still gate
///   the rescan.
/// - `PageCount` is excluded on purpose: the stored count comes from
///   the archive's real image entries, not the XML's claim.
/// - Issue summary is recorded under [`MetadataField::Description`],
///   matching the provider-apply vocabulary (`summary` is the PATCH
///   pin alias for the same column).
/// - Volume, publisher and cover date may fall back to filename/folder
///   inference; the caller passes which side won so those attribute as
///   `scanner_inference` instead of a file code.
fn file_provenance_plan(
    info: &ComicInfo,
    metron_fields: &std::collections::HashSet<String>,
    inferred: FileInferred,
) -> (
    Vec<(
        crate::metadata::MetadataField,
        crate::metadata::writers::SetBy,
    )>,
    Vec<crate::metadata::MetadataField>,
) {
    use crate::metadata::MetadataField as F;
    use crate::metadata::writers::SetBy;
    let has = |s: &Option<String>| s.as_deref().is_some_and(|v| !v.trim().is_empty());
    let file_set_by = |f: F| {
        if metron_fields.contains(&f.key()) {
            SetBy::MetronInfo
        } else {
            SetBy::ComicInfo
        }
    };
    let mut pairs: Vec<(F, SetBy)> = Vec::new();
    let mut absent: Vec<F> = Vec::new();
    let mut record = |field: F, present: bool, set_by_override: Option<SetBy>| {
        if present {
            pairs.push((field, set_by_override.unwrap_or_else(|| file_set_by(field))));
        } else {
            absent.push(field);
        }
    };
    record(F::Title, has(&info.title), None);
    record(F::Description, has(&info.summary), None);
    record(F::Notes, has(&info.notes), None);
    record(F::Imprint, has(&info.imprint), None);
    record(F::LanguageCode, has(&info.language_iso), None);
    record(F::AgeRating, has(&info.age_rating), None);
    record(F::Format, has(&info.format), None);
    record(F::Manga, has(&info.manga), None);
    record(F::ScanInformation, has(&info.scan_information), None);
    record(F::CommunityRating, info.community_rating.is_some(), None);
    record(
        F::CoverDate,
        inferred.cover_date_present,
        (!inferred.cover_date_from_file).then_some(SetBy::ScannerInference),
    );
    record(F::Characters, has(&info.characters), None);
    record(F::Teams, has(&info.teams), None);
    record(F::Locations, has(&info.locations), None);
    record(F::Tags, has(&info.tags), None);
    record(F::Genres, has(&info.genre), None);
    record(F::StoryArcs, has(&info.story_arc), None);
    let any_credit = [
        &info.writer,
        &info.penciller,
        &info.inker,
        &info.colorist,
        &info.letterer,
        &info.cover_artist,
        &info.editor,
        &info.translator,
    ]
    .into_iter()
    .any(has);
    record(F::Credits, any_credit, None);
    record(
        F::Volume,
        inferred.volume_present,
        (!inferred.volume_from_file).then_some(SetBy::ScannerInference),
    );
    record(
        F::Publisher,
        inferred.publisher_present,
        (!inferred.publisher_from_file).then_some(SetBy::ScannerInference),
    );
    (pairs, absent)
}

/// Mirror of `sidecar_compose::join_unambiguous_csv`. Joins with `; `
/// when any name contains a comma so the rollup's `split_csv` recovers
/// the structured boundaries instead of fragmenting `"Capes, Inc."`.
fn join_csv_unambiguous(names: &[String]) -> String {
    let sep = if names.iter().any(|n| n.contains(',')) {
        "; "
    } else {
        ", "
    };
    names.join(sep)
}

/// Spec §6.5 special_type detection. Heuristics applied in order:
///   1. `ComicInfo.Format` field — explicit author signal wins
///   2. Parent folder name (if set) matches the series-subfolder
///      allowlist (`Specials`/`Annuals`/`Oneshots`/...) — see
///      [`enumerate::is_series_subfolder_name`]. Closes the
///      `Series/Specials/Artbook 1.cbz` ↔ `Series - v01.cbz`
///      numbering collision documented in
///      `~/.claude/plans/scanner-nested-folders-1.0.md` M2.5.
///   3. Filename token: `Annual`, `_Annual_` → Annual
///   4. Filename token: `_SP_`, `Special` → Special
///   5. No recognizable issue number → OneShot
///   6. Otherwise → None
///
/// Then one override: a marker is relative to the series it sits in.
/// When `series_name` itself carries the marker — `The Amazing
/// Spider-Man Annual`, `Marvel Holiday Special`, `Batman: One-Shots` —
/// the issues *are* the run, so the matching tag is dropped (`None`)
/// whatever source produced it, `<Format>` included. `TPB` is never
/// dropped: a collected-editions series is still a series of TPBs.
/// Pass the series *folder* name (membership is folder-pinned); a
/// `Batman (2016)/Annuals/` layout keeps its annuals because the
/// series folder says nothing about annuals.
///
/// `parent_folder_name` should be the *immediate* parent folder's
/// name (`Path::file_name()`) when the archive lives in a subfolder of
/// the series folder, and `None` when it lives at the series folder
/// itself. Callers in the scanner derive this by comparing
/// `path.parent()` to the series folder.
pub fn detect_special_type(
    format: Option<&str>,
    filename: &str,
    has_number: bool,
    parent_folder_name: Option<&str>,
    series_name: Option<&str>,
) -> Option<&'static str> {
    let tag = detect_special_type_raw(format, filename, has_number, parent_folder_name)?;
    match series_name {
        Some(name) if series_name_carries_marker(name, tag) => None,
        _ => Some(tag),
    }
}

/// Does the series' own name carry the `tag` marker (`"annual"` /
/// `"special"` / `"one-shot"` as a whole word)? Tokenized on
/// non-alphanumerics so `"Semiannual"` and `"Specialists"` don't match
/// but `"Annuals"`, `"One Shot"`, `"One-Shots"` and `"Oneshot"` do.
pub fn series_name_carries_marker(series_name: &str, tag: &str) -> bool {
    let lower = series_name.to_ascii_lowercase();
    let tokens: Vec<&str> = lower
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|t| !t.is_empty())
        .collect();
    match tag {
        "Annual" => tokens.iter().any(|t| matches!(*t, "annual" | "annuals")),
        "Special" => tokens.iter().any(|t| matches!(*t, "special" | "specials")),
        "OneShot" => {
            tokens.iter().any(|t| matches!(*t, "oneshot" | "oneshots"))
                || tokens
                    .windows(2)
                    .any(|w| w[0] == "one" && matches!(w[1], "shot" | "shots"))
        }
        _ => false,
    }
}

fn detect_special_type_raw(
    format: Option<&str>,
    filename: &str,
    has_number: bool,
    parent_folder_name: Option<&str>,
) -> Option<&'static str> {
    if let Some(tag) = format.and_then(special_type_from_format) {
        return Some(tag);
    }
    if let Some(name) = parent_folder_name
        && let Some(tag) = special_type_from_subfolder(name)
    {
        return Some(tag);
    }
    let lower = filename.to_ascii_lowercase();
    if lower.contains("annual") {
        return Some("Annual");
    }
    if lower.contains("_sp_") || lower.contains(" sp ") || lower.contains("special") {
        return Some("Special");
    }
    if !has_number {
        return Some("OneShot");
    }
    None
}

/// Map a series-subfolder name (case-insensitive) to the
/// `special_type` it implies. Returns `None` for names outside the
/// allowlist, including the canonical "main run lives here" case
/// where the archive sits directly in the series folder.
fn special_type_from_subfolder(name: &str) -> Option<&'static str> {
    // One allowlist for layout classification and tagging — see
    // `enumerate::series_subfolder_kind` for which names count.
    super::enumerate::series_subfolder_kind(name)
}

/// Map a ComicInfo / MetronInfo `<Format>` to a `special_type`. Compared on
/// the lowercased alphanumerics, so `Trade Paper Back`, `trade-paperback`
/// and `TPB` agree. `None` for the run's own formats (`Single Issue`,
/// `Limited Series`, `Digital Chapter`) and anything unrecognised.
pub fn special_type_from_format(format: &str) -> Option<&'static str> {
    let key: String = format
        .chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect();
    match key.as_str() {
        "annual" => Some("Annual"),
        "oneshot" => Some("OneShot"),
        "special"
        | "80pagegiant"
        | "100pagegiant"
        | "giantsize"
        | "secretfiles"
        | "secretfilesorigins"
        | "secretfilesandorigins" => Some("Special"),
        "tpb" | "tradepaperback" | "graphicnovel" | "gn" | "hardcover" | "hc" | "omnibus"
        | "collectededition" | "collection" => Some("TPB"),
        _ => None,
    }
}

/// Why [`read_sidecar_entry`] returned no bytes.
#[derive(Debug)]
pub(crate) enum SidecarReadError {
    /// The entry is larger than the parser accepts. Carries the parser's
    /// own error ([`parsers::ParseError::TooLarge`]) so it is reported
    /// exactly as an oversized sidecar the parser rejected.
    TooLarge(parsers::ParseError),
    /// The archive could not read the entry.
    Read(ArchiveError),
}

/// Read a metadata sidecar entry (`ComicInfo.xml`, `MetronInfo.xml`) with
/// `cap` applied before the bytes are loaded (audit ARC-10): an entry whose
/// listed size is over the cap is refused without reading it, and every
/// other entry is read as a prefix of at most `cap + 1` bytes, so an entry
/// that lies about its size reaches the parser one byte over the cap and is
/// refused there with the same [`parsers::ParseError::TooLarge`]. Never
/// silently truncated and parsed.
pub(crate) fn read_sidecar_entry(
    archive: &mut dyn archive::ComicArchive,
    name: &str,
    cap: usize,
) -> Result<Vec<u8>, SidecarReadError> {
    let declared = archive.find(name).map(|e| e.uncompressed_size);
    if let Some(size) = declared
        && size > cap as u64
    {
        return Err(SidecarReadError::TooLarge(parsers::ParseError::TooLarge {
            actual: usize::try_from(size).unwrap_or(usize::MAX),
            limit: cap,
        }));
    }
    let bytes = archive
        .read_entry_prefix(name, cap.saturating_add(1))
        .map_err(SidecarReadError::Read)?;
    if bytes.len() > cap {
        return Err(SidecarReadError::TooLarge(parsers::ParseError::TooLarge {
            actual: bytes.len(),
            limit: cap,
        }));
    }
    Ok(bytes)
}

/// Read `series.json` from the folder root, if present. Returns `None`
/// silently when the file is missing or malformed (a malformed series.json
/// shouldn't block scanning — the spec calls for it as a hint).
///
/// Read through the no-follow walk from `library_root` (a link on the
/// folder path or at the name is never followed), at most 1 MiB.
pub fn read_series_json(library_root: &Path, folder: &Path) -> Option<SeriesMetadata> {
    let p = folder.join("series.json");
    let bytes = match crate::library::no_follow::read_sidecar(library_root, &p) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::InvalidData => {
            let shown = p.strip_prefix(library_root).unwrap_or(&p);
            tracing::warn!(path = %shown.display(), error = %e, "series.json ignored: larger than 1 MiB");
            return None;
        }
        Err(_) => return None,
    };
    match parsers::series_json::parse(&bytes) {
        Ok(s) => Some(s.metadata),
        Err(e) => {
            tracing::warn!(path = %p.display(), error = %e, "series.json parse failed; ignoring");
            None
        }
    }
}

/// Sample one archive in a folder for identity-resolution input. This is the
/// "first file's ComicInfo + filename inference" hint the spec §7.1 resolution
/// pipeline runs against; if the file can't be opened or has no ComicInfo,
/// filename inference still gives us a usable Series name (or the literal
/// "Unknown Series" fallback).
/// Build a [`filename::InferOpts`] from the library row. Matching-
/// accuracy-1.0 M7. Both flags default OFF; operators flip them
/// per-library via the settings card.
pub(crate) fn filename_opts(lib: &library::Model) -> filename::InferOpts {
    filename::InferOpts {
        ignore_leading_numbers: lib.filename_ignore_leading_numbers,
        assume_issue_one: lib.filename_assume_issue_one,
    }
}

pub fn peek_identity_hint(
    library_root: &Path,
    path: &Path,
    limits: ArchiveLimits,
    infer_opts: filename::InferOpts,
) -> SeriesIdentityHint {
    // Through the no-follow walk like every read of a library file; a
    // refused or unreadable archive contributes no metadata.
    let parsed = match crate::library::no_follow::open_library_file(library_root, path) {
        Ok(f) => parse_archive_with(
            archive::ArchiveFile::new(f, path),
            ParseMode::IdentityOnly,
            limits,
        ),
        Err(_) => ArchiveOutcome::Unreadable("archive not opened".to_owned()),
    };
    let info = match parsed {
        ArchiveOutcome::Ok { info, metron, .. } => {
            // Apply MetronInfo precedence so the identity hint reflects the
            // strongest available metadata. The won-field set is only
            // needed by the ingest's provenance writes, not for identity.
            let mut info = info;
            if let Some(m) = metron.as_ref() {
                let _ = merge_metron_into_comicinfo(&mut info, m);
            }
            info
        }
        _ => ComicInfo::default(),
    };
    let leaf = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let inferred = filename::infer_with_opts(leaf, infer_opts);

    let series_name = info
        .series
        .clone()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| {
            if !inferred.series.is_empty() {
                inferred.series.clone()
            } else {
                "Unknown Series".to_string()
            }
        });
    let resolved_year = info.year.or(inferred.year);
    SeriesIdentityHint {
        series_name,
        year: resolved_year,
        // Identity-time volume signal: ComicInfo gated through
        // `plausible_volume`, then filename inference (already gated
        // at parser level), then the folder-leaf V-token fallback
        // applied in `process_planned_folder`.
        volume: info
            .volume
            .filter(|&v| filename::plausible_volume(v, resolved_year))
            .or(inferred.volume),
        publisher: info.publisher.clone().or(inferred.publisher.clone()),
        imprint: info.imprint.clone(),
        language: info.language_iso.clone(),
        age_rating: info.age_rating.clone(),
        series_group: info.series_group.clone(),
        total_issues: info.count,
        comicvine_id: info.comicvine_series_id,
        metron_id: info.metron_series_id,
        explicit_match_key: None,
    }
}

/// Parse a ComicInfo `Number` value into a sortable f64.
/// Examples: "1" → 1.0, "1.5" → 1.5, "Annual 1" → 1.0 (best-effort).
pub fn parse_sort_number(s: &str) -> Option<f64> {
    let trimmed: String = s
        .chars()
        .filter(|c| c.is_ascii_digit() || *c == '.' || *c == '-')
        .collect();
    if trimmed.is_empty() {
        None
    } else {
        trimmed.parse().ok()
    }
}

/// Round a `DateTime<Utc>` down to microsecond precision so values written
/// to and read back from Postgres `timestamptz` compare byte-equal.
///
/// Filesystems on Linux (ext4, btrfs, xfs) and macOS (APFS) report mtime
/// with nanosecond precision; Postgres only stores microseconds. Without
/// this normalization, `row.file_mtime == fresh_fs_mtime` is always false
/// for files whose mtime has any sub-microsecond bits — which on a modern
/// FS is essentially every file — and the scanner's per-file fast path
/// silently never fires.
fn truncate_to_micros(t: chrono::DateTime<chrono::Utc>) -> chrono::DateTime<chrono::Utc> {
    let micros = t.timestamp_micros();
    chrono::DateTime::<chrono::Utc>::from_timestamp_micros(micros)
        .expect("timestamp_micros round-trip in the supported chrono range")
}

/// A Grand Comics Database issue id read from a ComicTagger `<Notes>`
/// trace (ComicInfo has no element for it). File tier, like the trio: it
/// never replaces a `user` or provider row.
async fn write_notes_gcd_id<C: ConnectionTrait>(
    db: &C,
    issue_id: &str,
    gcd_id: Option<i64>,
) -> Result<(), sea_orm::DbErr> {
    let Some(n) = gcd_id else { return Ok(()) };
    crate::metadata::writers::set_external_id(
        db,
        "issue",
        issue_id,
        &crate::metadata::identifier::Identifier::with_canonical_url(
            crate::metadata::identifier::Source::Gcd,
            n.to_string(),
            "issue",
        ),
        crate::metadata::writers::SetBy::ComicInfo,
    )
    .await?;
    Ok(())
}

/// Detect identifier tags in a series folder name —
/// `\[([a-z]{2,6})-(\d+)\]` resolved against the [`Source`] prefix
/// registry. Pre-tagged libraries (metron-tagger output, ComicTagger,
/// hand-tagged folders) emit one or more `[cv-12345]`, `[metron-67890]`,
/// `[gcd-…]` etc. tokens in the folder name. Each detected token
/// becomes an `external_ids` row on the series, letting the metadata-
/// providers matcher short-circuit on a known ID instead of running a
/// full search.
///
/// Source-agnostic by design: adding a new prefix needs only an entry
/// in `Source::from_str` (`crates/server/src/metadata/identifier.rs`).
/// Unknown prefixes are dropped silently. Mixed-case (`[CV-...]`) is
/// normalized by `Source::from_str`. Embedded tags (`Saga [cv-12345] (2012)`)
/// + trailing tags both work since the regex doesn't anchor.
///
/// metadata-providers-1.0 M8.
pub fn parse_series_folder_tags(folder_name: &str) -> Vec<crate::metadata::identifier::Identifier> {
    use crate::metadata::identifier::{Identifier, Source};
    // Hand-rolled to avoid adding a regex dep for one scanner pattern.
    // Walks the string once; on `[` looks for prefix-then-hyphen-then-
    // digits-then-`]`. Anything off-pattern is skipped, never panicked.
    let bytes = folder_name.as_bytes();
    let mut out: Vec<Identifier> = Vec::new();
    let mut seen: std::collections::HashSet<Source> = std::collections::HashSet::new();
    let mut i = 0;
    // 2..=12 covers every alias in `Source::from_str` (longest is
    // `mangaupdates` at 12). The plan's spec text wrote {2,6} but
    // immediately listed `comicvine` (9 chars) and `metron` (6) as
    // canonical — widening to 12 honors the alias list, which is the
    // real contract operators write to.
    const PREFIX_MIN: usize = 2;
    const PREFIX_MAX: usize = 12;
    while i < bytes.len() {
        if bytes[i] != b'[' {
            i += 1;
            continue;
        }
        let start = i + 1;
        let mut p = start;
        while p < bytes.len() && p - start < PREFIX_MAX && bytes[p].is_ascii_alphabetic() {
            p += 1;
        }
        let prefix_len = p - start;
        if !(PREFIX_MIN..=PREFIX_MAX).contains(&prefix_len) || p >= bytes.len() || bytes[p] != b'-'
        {
            i = start;
            continue;
        }
        let id_start = p + 1;
        let mut q = id_start;
        while q < bytes.len() && bytes[q].is_ascii_digit() {
            q += 1;
        }
        if q == id_start || q >= bytes.len() || bytes[q] != b']' {
            i = start;
            continue;
        }
        // Safe: prefix + id are ASCII slices we just walked byte-wise.
        let prefix = std::str::from_utf8(&bytes[start..p]).unwrap_or_default();
        let id = std::str::from_utf8(&bytes[id_start..q]).unwrap_or_default();
        match prefix.parse::<Source>() {
            Ok(source) => {
                // Dedupe by source — a folder with multiple tags for
                // the same provider keeps the first occurrence.
                // Subsequent rows would collide on the
                // (entity, source) unique key anyway; explicit skip
                // keeps the write path quiet.
                if seen.insert(source) {
                    out.push(Identifier::new(source, id));
                }
            }
            Err(_) => {
                // Unknown prefix — accept silently per the plan
                // ("unknown prefix ignored"). Operator can grep the
                // trace log if they suspect a typo.
                tracing::debug!(prefix, "scanner: ignoring unknown folder-tag prefix");
            }
        }
        i = q + 1;
    }
    out
}

/// Persist the [`parse_series_folder_tags`] output onto the series
/// row. Called once per `process_folder`, after series identity is
/// resolved. User-pinned values (`set_by='user'`) are protected by
/// `set_external_id`'s precedence rule.
///
/// metadata-providers-1.0 M8.
///
/// Returns how many external links the ids promoted to series
/// relationships (WP-8.2): this runs on every scan, mutating or not, so the
/// caller drops the similar-series cache itself when it's non-zero.
pub async fn write_series_folder_tags<C: ConnectionTrait>(
    db: &C,
    series_id: Uuid,
    folder_name: &str,
) -> Result<usize, sea_orm::DbErr> {
    let identifiers = parse_series_folder_tags(folder_name);
    let series_id_str = series_id.to_string();
    let mut promoted_pairs = 0;
    for identifier in identifiers {
        promoted_pairs += crate::metadata::writers::set_external_id_promoting(
            db,
            "series",
            &series_id_str,
            &identifier,
            crate::metadata::writers::SetBy::ScannerFolderTag,
        )
        .await?
        .1;
    }
    Ok(promoted_pairs)
}

/// Persist every MetronInfo `<ID source="...">` row as an
/// `external_ids` entry. Unknown sources (anything `Source::FromStr`
/// doesn't recognize) are skipped silently — a future MetronInfo
/// extension that adds a new source key shouldn't blow up the
/// scanner.
///
/// User-pinned values (`set_by='user'`) are protected by
/// `set_external_id`'s precedence rule, so this re-write is safe to
/// run on every rescan.
///
/// metadata-providers-1.0 M8.
/// Raise a `DuplicateExternalId` health finding for each provider ID a
/// write skipped because a live issue already owns it. The scan still
/// completes; the operator sees the collision in `/admin/findings`
/// instead of a wedged, retrying scan. The owner's file and number ride
/// along so the row can say whether the two files are copies of one
/// issue (remove one) or different issues sharing a tag (fix the id).
async fn emit_external_id_skips<C: ConnectionTrait>(
    db: &C,
    health: &mut HealthCollector,
    path: &Path,
    issue_id: &str,
    number: Option<&str>,
    skips: Vec<crate::metadata::writers::SkippedExternalId>,
) -> Result<(), sea_orm::DbErr> {
    for s in skips {
        let owner = entity::issue::Entity::find_by_id(s.owner.clone())
            .select_only()
            .column(entity::issue::Column::FilePath)
            .column(entity::issue::Column::NumberRaw)
            .into_tuple::<(String, Option<String>)>()
            .one(db)
            .await?;
        let (owner_path, owner_number) = match owner {
            Some((p, n)) => (Some(p), n),
            None => (None, None),
        };
        health.emit(IssueKind::DuplicateExternalId {
            path: path.to_path_buf(),
            source: s.source.as_str().to_owned(),
            external_id: s.external_id,
            owner_entity_id: s.owner,
            issue_id: Some(issue_id.to_owned()),
            number: number.map(str::to_owned),
            owner_path,
            owner_number,
        });
    }
    Ok(())
}

/// Barcode-carrying `external_ids` sources: ComicInfo's one `<GTIN>` and
/// MetronInfo's `<GTIN><UPC/><ISBN/>`.
const BARCODE_SOURCES: [&str; 3] = ["gtin", "upc", "isbn"];

/// One barcode, one `external_ids` row (audit 2026-11 WP A8).
///
/// ComicInfo has a single `<GTIN>`; MetronInfo splits it into `<UPC>` /
/// `<ISBN>`. The composer writes one barcode into both files
/// (`sidecar_compose::comicinfo_gtin`, MetronInfo's shape classification
/// of a `gtin` id), so a Folio-written archive names the same value under
/// two sources, and a plain ingest of both would add a second row of the
/// same barcode on every rescan: a `upc` row gained a `gtin` echo, and a
/// `gtin` row a `upc` / `isbn` one. This drops the echoes before either
/// writer runs:
///
/// - a MetronInfo `upc` / `isbn` (or pre-schema `gtin`) whose value the
///   issue already holds under **another** barcode source is skipped;
/// - ComicInfo's `<GTIN>` is skipped when the issue holds its value under
///   another source, or the MetronInfo of the same archive carries it as a
///   `upc` / `isbn` (the more specific spelling wins on a first ingest).
///
/// Values compare by `sidecar_compose::normalize_barcode` (no spaces or
/// hyphens). A barcode new to the issue still lands under its own source,
/// and a row whose value changed is rewritten as before. `issue_id` is
/// `None` for a freshly inserted row, which holds no ids yet. Returns the
/// ComicInfo GTIN to write and the MetronInfo ids map to write.
async fn dedupe_barcodes<C: ConnectionTrait>(
    db: &C,
    issue_id: Option<&str>,
    gtin: Option<&str>,
    metron_ids: Option<&BTreeMap<String, String>>,
) -> Result<(Option<String>, Option<BTreeMap<String, String>>), sea_orm::DbErr> {
    use crate::metadata::sidecar_compose::normalize_barcode;
    let file_has_barcode = gtin.is_some_and(|g| !g.trim().is_empty())
        || metron_ids.is_some_and(|m| BARCODE_SOURCES.iter().any(|s| m.contains_key(*s)));
    if !file_has_barcode {
        return Ok((gtin.map(str::to_owned), metron_ids.cloned()));
    }
    let held: Vec<(String, String)> = match issue_id {
        Some(id) => entity::external_id::Entity::find()
            .filter(entity::external_id::Column::EntityType.eq("issue"))
            .filter(entity::external_id::Column::EntityId.eq(id))
            .filter(entity::external_id::Column::Source.is_in(BARCODE_SOURCES))
            .all(db)
            .await?
            .into_iter()
            .map(|r| (r.source, normalize_barcode(&r.external_id)))
            .collect(),
        None => Vec::new(),
    };
    let held_elsewhere = |source: &str, value: &str| {
        held.iter()
            .any(|(s, v)| s.as_str() != source && v.as_str() == value)
    };
    let metron_ids = metron_ids.map(|m| {
        m.iter()
            .filter(|(source, value)| {
                !BARCODE_SOURCES.contains(&source.as_str())
                    || !held_elsewhere(source, &normalize_barcode(value))
            })
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<BTreeMap<_, _>>()
    });
    let gtin = gtin.filter(|g| {
        let g = normalize_barcode(g);
        let in_metron = metron_ids.as_ref().is_some_and(|m| {
            ["upc", "isbn"]
                .iter()
                .filter_map(|s| m.get(*s))
                .any(|v| normalize_barcode(v) == g)
        });
        !held_elsewhere("gtin", &g) && !in_metron
    });
    Ok((gtin.map(str::to_owned), metron_ids))
}

async fn write_metroninfo_external_ids<C: ConnectionTrait>(
    db: &C,
    entity_type: &str,
    entity_id: &str,
    ids: &BTreeMap<String, String>,
) -> Result<Vec<crate::metadata::writers::SkippedExternalId>, sea_orm::DbErr> {
    let mut skipped = Vec::new();
    for (raw_source, raw_id) in ids {
        let trimmed = raw_id.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(source) = raw_source.parse::<crate::metadata::identifier::Source>() else {
            tracing::debug!(
                entity_id,
                source = raw_source,
                "scanner: ignoring MetronInfo ID with unknown source"
            );
            continue;
        };
        if crate::metadata::writers::is_base_only_barcode(source, trimmed) {
            tracing::debug!(
                entity_id,
                source = raw_source,
                "scanner: MetronInfo barcode has no issue add-on; not an issue id"
            );
            continue;
        }
        let identifier = crate::metadata::identifier::Identifier::new(source, trimmed);
        if let crate::metadata::writers::SetExternalIdOutcome::SkippedConflict { owner } =
            crate::metadata::writers::set_external_id(
                db,
                entity_type,
                entity_id,
                &identifier,
                crate::metadata::writers::SetBy::MetronInfo,
            )
            .await?
        {
            skipped.push(crate::metadata::writers::SkippedExternalId {
                source,
                external_id: trimmed.to_owned(),
                owner,
            });
        }
    }
    Ok(skipped)
}

#[cfg(test)]
mod tests {
    use super::{CbrIngestAction, classify_convert_error};
    use crate::archive_rewrite::RewriteError;
    use crate::library::scanner::cbr_convert::CbrConvertError;

    fn refused(e: archive::ArchiveError) -> Option<CbrIngestAction> {
        classify_convert_error(&CbrConvertError::Rewrite(RewriteError::ArchiveErr(e)))
    }

    /// Every safety refusal the RAR / 7z readers or the CBZ writer can
    /// raise during conversion becomes its own finding, as does a damaged
    /// file; anything else keeps the generic skip.
    #[test]
    fn conversion_refusals_are_classified() {
        use archive::{ArchiveError, Cap, SafetyCheck};
        for check in [
            SafetyCheck::EntryCount,
            SafetyCheck::EntrySize,
            SafetyCheck::TotalSize,
            SafetyCheck::CompressionRatio,
            SafetyCheck::DecoderMemory,
        ] {
            match refused(ArchiveError::CapExceeded(Cap::new(check, "cap"))) {
                Some(CbrIngestAction::SkipRefused { check: got, .. }) => assert_eq!(got, check),
                other => panic!("{check:?}: {other:?}"),
            }
        }
        assert!(matches!(
            refused(ArchiveError::UnsafeEntry("../x".into())),
            Some(CbrIngestAction::SkipRefused {
                check: SafetyCheck::UnsafeEntryName,
                ..
            })
        ));
        // A file conversion could not read past is reported as damaged,
        // with the reader's reason, not as an unsupported format.
        match refused(ArchiveError::Malformed(
            "page p2.jpg: cbr header: bad".into(),
        )) {
            Some(CbrIngestAction::SkipMalformed(msg)) => {
                assert_eq!(msg, "damaged archive: page p2.jpg: cbr header: bad");
            }
            other => panic!("{other:?}"),
        }
        assert!(refused(ArchiveError::Encrypted).is_none());
        assert!(classify_convert_error(&CbrConvertError::UnknownContainer).is_none());
    }

    use super::*;

    /// A Folio-rewritten archive carries ComicInfo `<Year>/<Month>` (no
    /// day) beside MetronInfo `<CoverDate>YYYY-MM-01</CoverDate>` and
    /// `<AgeRating>Mature</AgeRating>` beside `Mature 17+`. Both files say
    /// the same thing, so the merge keeps ComicInfo's finer values and a
    /// rescan changes nothing (audit 2026-11 WP A4).
    #[test]
    fn metron_merge_treats_the_schema_spellings_as_agreement() {
        let mut info = ComicInfo {
            year: Some(2021),
            month: Some(7),
            day: None,
            age_rating: Some("Mature 17+".into()),
            format: Some("TPB".into()),
            ..ComicInfo::default()
        };
        let m = parsers::metroninfo::parse(
            br#"<?xml version="1.0"?>
<MetronInfo>
  <Series lang="en"><Name>Saga</Name><Format>Trade Paperback</Format></Series>
  <CoverDate>2021-07-01</CoverDate>
  <AgeRating>Mature</AgeRating>
  <URLs><URL primary="true">https://metron.cloud/issue/saga-1/</URL></URLs>
</MetronInfo>"#,
        )
        .unwrap();
        let won = merge_metron_into_comicinfo(&mut info, &m);
        assert_eq!(
            (info.year, info.month, info.day),
            (Some(2021), Some(7), None)
        );
        assert_eq!(info.age_rating.as_deref(), Some("Mature 17+"));
        assert!(!won.contains(&crate::metadata::MetadataField::AgeRating.key()));
        // The issue's own <Format> stands; the series format only fills a gap.
        assert_eq!(info.format.as_deref(), Some("TPB"));
        assert!(!won.contains(&crate::metadata::MetadataField::Format.key()));
        assert_eq!(info.language_iso.as_deref(), Some("en"));
        assert_eq!(
            info.web.as_deref(),
            Some("https://metron.cloud/issue/saga-1/")
        );
    }

    /// A MetronInfo that disagrees still wins: a different month, a real
    /// day, a different rating, a format where ComicInfo has none.
    #[test]
    fn metron_merge_still_wins_on_disagreement() {
        let mut info = ComicInfo {
            year: Some(2021),
            month: Some(6),
            day: None,
            age_rating: Some("Teen".into()),
            ..ComicInfo::default()
        };
        let m = parsers::metroninfo::parse(
            br#"<?xml version="1.0"?>
<MetronInfo>
  <Series><Name>Saga</Name><Format>Limited Series</Format></Series>
  <CoverDate>2021-07-01</CoverDate>
  <AgeRating>Mature</AgeRating>
</MetronInfo>"#,
        )
        .unwrap();
        let won = merge_metron_into_comicinfo(&mut info, &m);
        assert_eq!(
            (info.year, info.month, info.day),
            (Some(2021), Some(7), Some(1))
        );
        assert_eq!(info.age_rating.as_deref(), Some("Mature"));
        assert!(won.contains(&crate::metadata::MetadataField::AgeRating.key()));
        assert_eq!(info.format.as_deref(), Some("Limited Series"));
        assert!(won.contains(&crate::metadata::MetadataField::Format.key()));

        // A year-only ComicInfo beside the `YYYY-01-01` the composer
        // writes for it stays year-only.
        let mut info = ComicInfo {
            year: Some(2021),
            ..ComicInfo::default()
        };
        let m = parsers::metroninfo::parse(
            br#"<MetronInfo><CoverDate>2021-01-01</CoverDate></MetronInfo>"#,
        )
        .unwrap();
        merge_metron_into_comicinfo(&mut info, &m);
        assert_eq!((info.year, info.month, info.day), (Some(2021), None, None));
        // …but a January date against a different year is data.
        let mut info = ComicInfo {
            year: Some(2020),
            ..ComicInfo::default()
        };
        merge_metron_into_comicinfo(&mut info, &m);
        assert_eq!(
            (info.year, info.month, info.day),
            (Some(2021), Some(1), Some(1))
        );

        // A genuine day (not the 1st) replaces an undeclared one.
        let mut info = ComicInfo {
            year: Some(2021),
            month: Some(7),
            day: None,
            ..ComicInfo::default()
        };
        let m = parsers::metroninfo::parse(
            br#"<MetronInfo><CoverDate>2021-07-14</CoverDate></MetronInfo>"#,
        )
        .unwrap();
        merge_metron_into_comicinfo(&mut info, &m);
        assert_eq!(info.day, Some(14));

        // `Single Issue` is the periodical default and fills nothing.
        let mut info = ComicInfo::default();
        let m = parsers::metroninfo::parse(
            br#"<MetronInfo><Series><Name>S</Name><Format>Single Issue</Format></Series></MetronInfo>"#,
        )
        .unwrap();
        merge_metron_into_comicinfo(&mut info, &m);
        assert_eq!(info.format, None);
    }

    #[test]
    fn sort_number_parses_numerics() {
        assert_eq!(parse_sort_number("1"), Some(1.0));
        assert_eq!(parse_sort_number("1.5"), Some(1.5));
        assert_eq!(parse_sort_number("100"), Some(100.0));
        assert_eq!(parse_sort_number("Annual 1"), Some(1.0));
        assert_eq!(parse_sort_number("not-a-number"), None);
    }

    #[test]
    fn truncate_to_micros_drops_nanos() {
        // 2026-01-15T08:30:45.123456789 → ...123456 after truncation.
        let with_nanos =
            chrono::DateTime::<chrono::Utc>::from_timestamp(1_768_530_645, 123_456_789)
                .expect("valid timestamp");
        let truncated = truncate_to_micros(with_nanos);
        assert_eq!(truncated.timestamp_micros(), 1_768_530_645_123_456);
        // The discarded nanoseconds register as zero in the result's ns field.
        assert_eq!(
            truncated.timestamp_subsec_nanos(),
            123_456_000,
            "sub-microsecond bits must be cleared",
        );
    }

    #[test]
    fn truncate_to_micros_is_idempotent() {
        // Already at microsecond precision — must round-trip byte-equal.
        let micros_only =
            chrono::DateTime::<chrono::Utc>::from_timestamp(1_768_530_645, 123_456_000)
                .expect("valid timestamp");
        assert_eq!(truncate_to_micros(micros_only), micros_only);
    }

    #[test]
    fn detect_special_type_uses_subfolder_when_filename_silent() {
        // Filename has a number, no recognizable token, but the
        // parent folder is `Specials` → Special wins.
        assert_eq!(
            detect_special_type(None, "Artbook 1.cbz", true, Some("Specials"), None),
            Some("Special"),
        );
        assert_eq!(
            detect_special_type(None, "Vol 2024.cbz", true, Some("Annuals"), None),
            Some("Annual"),
        );
        assert_eq!(
            detect_special_type(None, "Ashcan 1.cbz", true, Some("Oneshots"), None),
            Some("OneShot"),
        );
        // Allowlist is case-insensitive.
        assert_eq!(
            detect_special_type(None, "Artbook 1.cbz", true, Some("SPECIALS"), None),
            Some("Special"),
        );
        // Non-allowlist subfolder name doesn't trigger the path rule.
        assert_eq!(
            detect_special_type(None, "Foo 001.cbz", true, Some("Volume 2"), None),
            None,
        );
    }

    /// A series that *is* the annuals (`The Amazing Spider-Man Annual
    /// (1965)`): the "Annual" every filename carries describes the series,
    /// not a special within it. Whatever source produced the tag —
    /// filename, `<Format>`, even an `Annuals/` subfolder — it's dropped.
    #[test]
    fn detect_special_type_series_named_for_the_marker_is_the_run() {
        let series = Some("The Amazing Spider-Man Annual (1965)");
        assert_eq!(
            detect_special_type(None, "Spider-Man Annual V1964 001.cbz", true, None, series),
            None,
        );
        assert_eq!(
            detect_special_type(
                Some("Annual"),
                "Spider-Man Annual 002.cbz",
                true,
                None,
                series
            ),
            None,
        );
        assert_eq!(
            detect_special_type(None, "x 003.cbz", true, Some("Annuals"), series),
            None,
        );
        // Only the matching marker is dropped: a special inside an
        // annuals series is still a special.
        assert_eq!(
            detect_special_type(
                Some("Special"),
                "Spider-Man Annual Special.cbz",
                true,
                None,
                series
            ),
            Some("Special"),
        );
        assert_eq!(
            detect_special_type(
                None,
                "Marvel Holiday Special 001.cbz",
                true,
                None,
                Some("Marvel Holiday Special")
            ),
            None,
        );
        assert_eq!(
            detect_special_type(
                None,
                "Origin.cbz",
                false,
                None,
                Some("Batman: One-Shots (2020)")
            ),
            None,
        );
        // A TPB series keeps its TPBs.
        assert_eq!(
            detect_special_type(Some("TPB"), "Saga Vol 1.cbz", true, None, Some("Saga TPB")),
            Some("TPB"),
        );
        // The ordinary layout is untouched: `Batman (2016)/Annuals/…` is
        // still an annual, and "Semiannual" is not the word "annual".
        assert_eq!(
            detect_special_type(
                None,
                "Batman Annual 001.cbz",
                true,
                Some("Annuals"),
                Some("Batman (2016)")
            ),
            Some("Annual"),
        );
        assert!(!series_name_carries_marker("Semiannual Report", "Annual"));
        assert!(series_name_carries_marker("Doctor Aphra Annual", "Annual"));
        assert!(series_name_carries_marker("Star Wars: One Shot", "OneShot"));
    }

    #[test]
    fn detect_special_type_formats_compare_on_alphanumerics() {
        // ComicVine / Mylar / Metron spellings all agree after
        // normalisation; the run's own formats stay untagged.
        for f in [
            "TPB",
            "Trade Paper Back",
            "trade-paperback",
            "Hardcover",
            "HC",
            "Omnibus",
        ] {
            assert_eq!(special_type_from_format(f), Some("TPB"), "{f}");
        }
        for f in [
            "80-Page Giant",
            "Secret Files & Origins",
            "Giant-Size",
            "SPECIAL",
        ] {
            assert_eq!(special_type_from_format(f), Some("Special"), "{f}");
        }
        assert_eq!(special_type_from_format("One-Shot"), Some("OneShot"));
        assert_eq!(special_type_from_format("one_shot"), Some("OneShot"));
        assert_eq!(special_type_from_format("Annual"), Some("Annual"));
        for f in ["Single Issue", "Limited Series", "Digital Chapter", ""] {
            assert_eq!(special_type_from_format(f), None, "{f:?}");
        }
        assert_eq!(
            detect_special_type(
                Some("Trade Paper Back"),
                "Flash by Johns v01.cbz",
                true,
                None,
                None
            ),
            Some("TPB"),
        );
    }

    #[test]
    fn detect_special_type_accepts_decorated_bucket_folders() {
        // Real-world bucket names: a marker with scanner tags after it, or
        // a series-prefixed marker without a year group.
        assert_eq!(
            detect_special_type(
                None,
                "The Flash Annual 01 (1987).cbz",
                true,
                Some("Annuals (01-13)(1987-2000)(digital)"),
                Some("The Flash (1987)")
            ),
            Some("Annual"),
        );
        assert_eq!(
            detect_special_type(
                None,
                "Secret Origins 041 (1989).cbz",
                true,
                Some("The Flash v2 Extras"),
                Some("The Flash (1987)")
            ),
            Some("Special"),
        );
        assert_eq!(
            detect_special_type(
                None,
                "Saga Book 1.cbz",
                true,
                Some("Collected Editions"),
                None
            ),
            Some("TPB"),
        );
        // A year group marks a series folder, not a bucket.
        assert_eq!(
            detect_special_type(
                None,
                "x 001.cbz",
                true,
                Some("The Flash Annual (2012)"),
                None
            ),
            None,
        );
    }

    #[test]
    fn detect_special_type_format_beats_subfolder() {
        // ComicInfo Format wins over path hint.
        assert_eq!(
            detect_special_type(
                Some("Annual"),
                "Artbook 1.cbz",
                true,
                Some("Specials"),
                None
            ),
            Some("Annual"),
        );
    }

    #[test]
    fn detect_special_type_subfolder_beats_filename_token() {
        // The `_sp_` filename token would normally classify as Special.
        // The Annuals parent must win because path-derived runs before
        // filename heuristics.
        assert_eq!(
            detect_special_type(None, "x_sp_y 001.cbz", true, Some("Annuals"), None),
            Some("Annual"),
        );
    }

    #[test]
    fn detect_special_type_no_parent_falls_back_to_filename() {
        // No parent means the archive sits directly in the series
        // folder. Filename heuristics still run.
        assert_eq!(
            detect_special_type(None, "Series Annual 2024.cbz", true, None, None),
            Some("Annual"),
        );
        assert_eq!(
            detect_special_type(None, "Series Origin.cbz", false, None, None),
            Some("OneShot"),
        );
        assert_eq!(
            detect_special_type(None, "Series 001.cbz", true, None, None),
            None
        );
    }

    // ─────────────────────────────────────────────────────────────
    // metadata-providers-1.0 M8 — folder-name identifier tags.
    // ─────────────────────────────────────────────────────────────

    fn tag_pair(folder: &str) -> Vec<(String, String)> {
        parse_series_folder_tags(folder)
            .into_iter()
            .map(|i| (i.source.as_str().to_owned(), i.id))
            .collect()
    }

    #[test]
    fn folder_tags_recognize_canonical_prefixes() {
        // Every prefix the plan calls out (`cv`, `comicvine`, `metron`,
        // `gcd`, `marvel`, `locg`) resolves through the same
        // `Source::from_str` registry the rest of the codebase uses.
        assert_eq!(
            tag_pair("Saga (2012) [cv-12345]"),
            vec![("comicvine".into(), "12345".into())]
        );
        assert_eq!(
            tag_pair("Saga (2012) [comicvine-12345]"),
            vec![("comicvine".into(), "12345".into())]
        );
        assert_eq!(
            tag_pair("Saga (2012) [metron-67890]"),
            vec![("metron".into(), "67890".into())]
        );
        assert_eq!(
            tag_pair("Saga (2012) [gcd-111]"),
            vec![("gcd".into(), "111".into())]
        );
        assert_eq!(
            tag_pair("Saga (2012) [marvel-222]"),
            vec![("marvel".into(), "222".into())]
        );
        assert_eq!(
            tag_pair("Saga (2012) [locg-333]"),
            vec![("locg".into(), "333".into())]
        );
    }

    #[test]
    fn folder_tags_mixed_case_normalizes() {
        // Source::from_str lowercases internally, so authors writing
        // `[CV-...]`, `[Comicvine-...]`, `[METRON-...]` all land on
        // the same Source — operators copy-paste from a variety of
        // tools and we shouldn't punish stylistic drift.
        assert_eq!(
            tag_pair("Saga [CV-12345]"),
            vec![("comicvine".into(), "12345".into())]
        );
        assert_eq!(
            tag_pair("Saga [Comicvine-12345]"),
            vec![("comicvine".into(), "12345".into())]
        );
        assert_eq!(
            tag_pair("Saga [METRON-67890]"),
            vec![("metron".into(), "67890".into())]
        );
    }

    #[test]
    fn folder_tags_multiple_sources_in_one_name() {
        let pairs = tag_pair("Saga (2012) [cv-12345] [metron-67890] [gcd-111]");
        assert_eq!(pairs.len(), 3);
        assert!(pairs.contains(&("comicvine".into(), "12345".into())));
        assert!(pairs.contains(&("metron".into(), "67890".into())));
        assert!(pairs.contains(&("gcd".into(), "111".into())));
    }

    #[test]
    fn folder_tags_embedded_vs_trailing() {
        // Tags anywhere in the string are accepted — embedded between
        // words (`Saga [cv-12345] (2012)`) and trailing
        // (`Saga (2012) [cv-12345]`) are both common authoring styles.
        assert_eq!(
            tag_pair("Saga [cv-12345] (2012)"),
            vec![("comicvine".into(), "12345".into())]
        );
        assert_eq!(
            tag_pair("[cv-12345] Saga (2012)"),
            vec![("comicvine".into(), "12345".into())]
        );
    }

    #[test]
    fn folder_tags_unknown_prefix_silently_ignored() {
        // Per the plan: "unknown prefix ignored". A typo or a
        // not-yet-supported source shouldn't break ingest.
        assert_eq!(tag_pair("Saga (2012) [foo-12345]"), Vec::new());
        assert_eq!(
            tag_pair("Saga (2012) [xy-12345] [cv-1]"),
            vec![("comicvine".into(), "1".into())]
        );
    }

    #[test]
    fn folder_tags_malformed_tokens_skipped() {
        // Off-pattern tokens — empty id, alpha id, missing hyphen,
        // unclosed bracket — must not panic or yield bogus rows.
        assert_eq!(tag_pair("Saga [cv-]"), Vec::new());
        assert_eq!(tag_pair("Saga [cv-abc]"), Vec::new());
        assert_eq!(tag_pair("Saga [cv12345]"), Vec::new());
        assert_eq!(tag_pair("Saga [cv-12345"), Vec::new());
        assert_eq!(tag_pair("Saga cv-12345]"), Vec::new());
        assert_eq!(tag_pair("Saga (2012)"), Vec::new());
        assert_eq!(tag_pair(""), Vec::new());
    }

    #[test]
    fn folder_tags_dedupe_same_source() {
        // Two tags for the same provider in one folder name keep the
        // first occurrence — the (entity, source) unique key on
        // external_ids would reject the second anyway; explicit dedupe
        // keeps the write loop quiet.
        let pairs = tag_pair("Saga [cv-1] [cv-2]");
        assert_eq!(pairs, vec![("comicvine".into(), "1".into())]);
    }

    fn cbz_with(dir: &Path, entries: &[(&str, &[u8])]) -> PathBuf {
        use std::io::Write;
        let path = dir.join("sidecar.cbz");
        let mut zw = zip::ZipWriter::new(std::fs::File::create(&path).unwrap());
        // Stored: a highly compressible sidecar would otherwise trip the
        // compression-ratio cap and be dropped from the entry list.
        let opts = zip::write::SimpleFileOptions::default()
            .compression_method(zip::CompressionMethod::Stored);
        for (name, bytes) in entries {
            zw.start_file(*name, opts).unwrap();
            zw.write_all(bytes).unwrap();
        }
        zw.finish().unwrap();
        path
    }

    /// Audit ARC-10: an oversized sidecar is refused from its listed size,
    /// before its bytes are loaded, with the parser's own `TooLarge`; a
    /// small one reads whole.
    #[test]
    fn sidecar_reads_apply_the_cap_before_loading() {
        let dir = tempfile::tempdir().unwrap();
        let png = b"\x89PNG\r\n\x1a\n0000";
        // 2 MiB, over the 1 MiB cap.
        let big = vec![b' '; 2 * 1024 * 1024];
        let path = cbz_with(
            dir.path(),
            &[
                ("p1.png", png),
                ("ComicInfo.xml", &big),
                ("MetronInfo.xml", b"<MetronInfo/>"),
            ],
        );
        let mut a = archive::open_path_unchecked(&path, ArchiveLimits::default()).unwrap();
        let cap = parsers::comicinfo::MAX_INPUT_BYTES;
        match read_sidecar_entry(a.as_mut(), "ComicInfo.xml", cap) {
            Err(SidecarReadError::TooLarge(e)) => {
                assert_eq!(
                    e.to_string(),
                    format!("input too large: {} > {cap} bytes", big.len())
                );
            }
            other => panic!("expected TooLarge, got {other:?}"),
        }
        let small = read_sidecar_entry(a.as_mut(), "MetronInfo.xml", cap).unwrap();
        assert_eq!(small, b"<MetronInfo/>");

        // The scan reports it the way an oversized sidecar always was: a
        // malformed ComicInfo with the parser's message.
        let (outcome, _, _) = parse_archive_timed(
            archive::ArchiveFile::open_path_unchecked(&path).unwrap(),
            ArchiveLimits::default(),
            false,
        );
        match outcome {
            ArchiveOutcome::Malformed(msg) => {
                assert!(
                    msg.starts_with("ComicInfo.xml parse: input too large"),
                    "{msg}"
                );
            }
            _ => panic!("expected a malformed-ComicInfo outcome"),
        }
    }
}
