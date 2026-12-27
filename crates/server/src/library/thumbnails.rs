//! Cover + per-page thumbnail generation.
//!
//! Two variants:
//!   - **`Cover`** — page 0 only, large (`COVER_MAX_WIDTH`), Lanczos3 + q=80.
//!     Drives library / series / issue cover grids.
//!   - **`Strip`** — every page, small (`STRIP_MAX_WIDTH`), Triangle + q=50.
//!     Drives the reader page-strip overlay.
//!
//! Versioning: a single [`THUMBNAIL_VERSION`] constant lets us evolve the
//! pipeline (size / filter / quality) without ad-hoc migrations. The post-scan
//! cover worker stamps each successful issue with the current value; the
//! catchup sweep finds rows with `thumbnail_version < CURRENT` and re-enqueues.
//! Bump the constant when you change a generation parameter (note: format
//! choice is per-library now, not part of the version).
//!
//! Format is per-library (`libraries.thumbnail_format`): one of `webp` (the
//! default), `jpeg`, or `png`. The on-disk extension matches the format.
//! Reads are format-agnostic — `find_existing_*` probes all known
//! extensions, so a library mid-format-change keeps serving its old thumbs
//! until the admin force-recreates.
//!
//! Path scheme on disk (under `data_dir/thumbs/`):
//!   - Cover (page 0)  → `<issue_id>.<ext>`
//!     (kept at the top level for backwards compat with the cover-URL
//!     builders in series.rs / issues.rs — don't move)
//!   - Strip page N     → `<issue_id>/s/<n>.<ext>`
//!
//! `generate_*` functions take a borrowed archive handle so callers can hold
//! a cached CBZ handle or let post-scan workers use any scanner-supported
//! archive format without duplicating thumbnail logic.

use archive::{ArchiveEntry, ArchiveError, ComicArchive};
use fast_image_resize::{
    FilterType as FirFilter, PixelType, ResizeAlg, ResizeOptions, Resizer,
    images::{Image as FirImage, ImageRef as FirImageRef},
};
use image::{
    DynamicImage, GenericImageView, ImageEncoder,
    codecs::{
        jpeg::JpegEncoder,
        png::{CompressionType, FilterType as PngFilterType, PngEncoder},
    },
};
use rayon::prelude::*;
use sea_orm::EntityTrait;
use std::fs;
use std::io::Cursor;
use std::path::{Path, PathBuf};

/// Bump when any per-variant constant below changes (or when a generation
/// parameter affecting visual output changes). Format selection is
/// per-library and not part of this version. Reads with `thumbnail_version
/// < CURRENT` get re-enqueued by the catchup sweep.
///
/// v2: WebP encoder switched from `image`'s lossless-only codec to libwebp
/// (`webp` crate) at q=80/q=50. Files shrink 5-10×; visual output changes
/// noticeably (lossless → lossy), which is why the version bumped.
///
/// v3: resize swapped from `image::imageops::resize` (scalar Lanczos3 /
/// Triangle) to `fast_image_resize` (SIMD Convolution). Output bytes
/// differ from v2 at the sub-pixel level even though the visual filter is
/// equivalent (Triangle ≈ Bilinear). Bumping forces a one-time recompute
/// so admins don't end up serving a mix of v2/v3 bytes for the same issue.
///
/// v4: `STRIP_MAX_WIDTH` raised from 160 → 400 px. The reader page-strip
/// scales the active thumbnail by 1.6× and renders double-page spreads at
/// `w-48` (192 CSS px), which reaches ~614 device px on a 2× DPR display
/// — far past what a 160 px source can paint without visible blur. 400 px
/// is the smallest source that stays crisp at the active scale on common
/// HiDPI hardware. Bumping forces a one-time strip recompute via the
/// catchup sweep; cover variant is unchanged.
///
/// v5: wraparound covers are cropped to the front half before the cover
/// variants are encoded (see [`front_cover_crop`]). A cover page whose
/// aspect is landscape past [`SPREAD_ASPECT_RATIO`] is a back+front
/// spread scanned as one image; the 2:3 cover tile used to `object-cover`
/// its centre — half back cover, half front, title sliced. The catchup
/// sweep re-enqueues every issue; the worker only wipes + re-encodes the
/// covers the crop actually applies to (portrait covers keep their bytes
/// and ETags), so the bump costs one decode per issue, not a re-encode.
///
/// v6: two cases the v5 half-crop got wrong. A three-panel gatefold
/// (back | front | fold-out flap, aspect ≥ [`GATEFOLD_ASPECT_RATIO`];
/// Chew #15, Uncanny X-Men #275) now keeps its middle third, and a
/// natively landscape book (Marvel Infinite Comics: every page 4:3) keeps
/// its whole cover ([`FrontCoverSide::Whole`]). The worker wipes every
/// stale wide cover — not only the ones the crop still applies to — so a
/// landscape book's half-cropped v5 thumbnail is replaced too.
pub const THUMBNAIL_VERSION: i32 = 6;

/// Width ÷ height at or above which a page is treated as a two-page
/// spread. One constant, three consumers: the scanner's `double_page`
/// inference (`scanner::process`), the reader's `SPREAD_ASPECT_RATIO`
/// in `web/lib/reader/spreads.ts`, and the cover crop below. A single
/// US-comic page is ≈ 0.65, a spread ≈ 1.30; 1.2 sits safely between
/// them (validated against the Geiger 004 fixture). Change all three
/// together.
pub const SPREAD_ASPECT_RATIO: f32 = parsers::comicinfo::SPREAD_ASPECT_RATIO;

/// Which half of a wraparound cover holds the front cover.
///
/// A wraparound is one image spanning the back cover, spine and front
/// cover of the printed book. Western (left-to-right) books put the
/// front on the **right** half; right-to-left books (manga) put it on
/// the **left**. The side follows the issue's resolved reading direction
/// — see [`FrontCoverSide::resolve`].
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum FrontCoverSide {
    /// Left-to-right books: front cover is the right half.
    #[default]
    Right,
    /// Right-to-left books: front cover is the left half.
    Left,
    /// The book itself is landscape (most pages are as wide as the
    /// cover — e.g. Marvel Infinite Comics at 4:3), so a wide cover page
    /// is one page, not a spread: keep it whole. See
    /// [`is_landscape_native`].
    Whole,
}

impl FrontCoverSide {
    /// Resolve the front-cover side from the same precedence chain the
    /// reader uses for reading direction, minus the per-user preference
    /// (a cover thumbnail is shared by every user):
    ///
    /// 1. ComicInfo `<Manga>YesAndRightToLeft</Manga>` on the issue
    /// 2. `series.reading_direction` (`"rtl"` / `"ltr"`)
    /// 3. `library.default_reading_direction`
    /// 4. left-to-right
    pub fn resolve(
        issue_manga: Option<&str>,
        series_direction: Option<&str>,
        library_default_direction: Option<&str>,
    ) -> Self {
        if issue_manga == Some("YesAndRightToLeft") {
            return Self::Left;
        }
        let dir = series_direction
            .filter(|d| matches!(*d, "rtl" | "ltr"))
            .or(library_default_direction);
        match dir {
            Some("rtl") => Self::Left,
            _ => Self::Right,
        }
    }

    /// Stable string for tracing fields.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Right => "right",
            Self::Left => "left",
            Self::Whole => "whole",
        }
    }
}

/// Which half of a wraparound cover is the front, for `issue`. Reads the
/// parent series' `reading_direction` and the library's default and
/// feeds them through [`FrontCoverSide::resolve`]. Lookup failures fall
/// back to left-to-right (front on the right) — the common case, and a
/// wrong guess only mis-crops until the next regen.
pub async fn resolve_front_cover_side<C: sea_orm::ConnectionTrait>(
    db: &C,
    issue: &entity::issue::Model,
) -> FrontCoverSide {
    if is_landscape_native(&issue.pages, issue.cover_page_index) {
        return FrontCoverSide::Whole;
    }
    let series_dir = entity::series::Entity::find_by_id(issue.series_id)
        .one(db)
        .await
        .ok()
        .flatten()
        .and_then(|s| s.reading_direction);
    let library_dir = entity::library::Entity::find_by_id(issue.library_id)
        .one(db)
        .await
        .ok()
        .flatten()
        .map(|l| l.default_reading_direction);
    FrontCoverSide::resolve(
        issue.manga.as_deref(),
        series_dir.as_deref(),
        library_dir.as_deref(),
    )
}

/// Does this page's aspect read as a wraparound / two-page spread?
pub fn is_spread_dimensions(width: u32, height: u32) -> bool {
    height > 0 && (width as f32 / height as f32) >= SPREAD_ASPECT_RATIO
}

/// Width ÷ height at or above which a wide cover page is a three-panel
/// gatefold (back | front | fold-out flap) rather than a two-page
/// wraparound. Three US pages side by side are ≈ 1.95, two ≈ 1.30; the
/// widest two-panel cover in a 22k-issue library measured 1.61, the
/// gatefolds (Chew #15, Uncanny X-Men #275) 1.87–1.92.
pub const GATEFOLD_ASPECT_RATIO: f32 = 1.7;

/// Is this issue a natively landscape book? True when more than half of
/// the non-cover pages with recorded dimensions in the scanner's `pages`
/// JSON are spread-shaped (≥ [`SPREAD_ASPECT_RATIO`]), with at least two
/// measured. A portrait book with many spreads stays well under half;
/// a book whose every page is 4:3 (Marvel Infinite Comics) is at 100%.
/// Missing or malformed dimensions read as "not landscape", which keeps
/// the wraparound crop — the common case.
pub fn is_landscape_native(pages: &serde_json::Value, cover_page_index: i32) -> bool {
    let Some(pages) = pages.as_array() else {
        return false;
    };
    let dim = |p: &serde_json::Value, k: &str| p.get(k).and_then(serde_json::Value::as_u64);
    let (mut measured, mut wide) = (0usize, 0usize);
    for p in pages {
        let image = p.get("image").and_then(serde_json::Value::as_i64);
        if image == Some(i64::from(cover_page_index)) {
            continue;
        }
        let (Some(w), Some(h)) = (dim(p, "image_width"), dim(p, "image_height")) else {
            continue;
        };
        let (Ok(w), Ok(h)) = (u32::try_from(w), u32::try_from(h)) else {
            continue;
        };
        if h == 0 {
            continue;
        }
        measured += 1;
        if is_spread_dimensions(w, h) {
            wide += 1;
        }
    }
    measured >= 2 && wide * 2 > measured
}

/// Crop a wide cover page down to its front cover. Returns `None` when
/// the page is portrait (nothing to crop) or the book is landscape
/// ([`FrontCoverSide::Whole`]) so callers can keep the original without
/// a copy.
///
/// - **Wraparound** (two panels): exactly half the width — every
///   wraparound we've measured (Ignition Press, Image, DC) is two
///   identical-width pages side by side; a thin spine sliver, when
///   present, lands on the inner edge and is invisible at thumbnail size.
///   The half follows `side`.
/// - **Gatefold** (≥ [`GATEFOLD_ASPECT_RATIO`], three panels): the
///   middle third, whatever the reading direction — the front sits
///   between the back cover and the fold-out flap.
pub fn front_cover_crop(img: &DynamicImage, side: FrontCoverSide) -> Option<DynamicImage> {
    let (w, h) = img.dimensions();
    if side == FrontCoverSide::Whole || !is_spread_dimensions(w, h) {
        return None;
    }
    if w as f32 / h as f32 >= GATEFOLD_ASPECT_RATIO {
        let third = w / 3;
        return Some(img.crop_imm(third, 0, third, h));
    }
    let half = w / 2;
    let x = match side {
        FrontCoverSide::Right | FrontCoverSide::Whole => w - half,
        FrontCoverSide::Left => 0,
    };
    Some(img.crop_imm(x, 0, half, h))
}

/// Cover variant — used by the issue / series / library card grids. Wide
/// enough to render at 2× on a typical Retina card without blurring; small
/// enough to keep total disk usage reasonable for large libraries.
pub const COVER_MAX_WIDTH: u32 = 600;
const COVER_FILTER: FirFilter = FirFilter::Lanczos3;
pub const DEFAULT_COVER_QUALITY: u8 = 80;

/// Small cover variant (audit G9). The 600px cover is the *2×* tier — it
/// renders crisp at the largest card (280 CSS px) on a 2× DPR display. The
/// far more common case is a small card (the 160px grid default) or a 1× DPR
/// screen, where 600px is ~4× more pixels than painted. This half-width
/// variant lets `Cover`'s `srcset` hand the browser a right-sized image
/// (fewer bytes, identical visible quality), with the 600px as the upper
/// `srcset` step. Same Lanczos3 filter + WebP quality as the full cover.
pub const COVER_SMALL_WIDTH: u32 = 300;

/// Strip variant — feeds the reader page-strip overlay. Inactive thumbs
/// render at `w-24` (96 CSS px) for singles or `w-48` (192 CSS px) for
/// double-page spreads. The *active* thumb gets `scale-[1.6]`, so a
/// double-page active thumb paints at 192 × 1.6 = 307 CSS px = ~614 device
/// px on a 2× DPR display. 400 px is the smallest source that lands a
/// reasonably-crisp active preview without overshooting into cover-sized
/// disk cost; the file-size delta over the old 160 px cap is roughly 2-3×
/// in WebP at the same quality.
pub const STRIP_MAX_WIDTH: u32 = 400;
/// `image::imageops::FilterType::Triangle` was effectively a bilinear
/// filter; `fast_image_resize::FilterType::Bilinear` is the direct
/// equivalent under the new SIMD path.
const STRIP_FILTER: FirFilter = FirFilter::Bilinear;
pub const DEFAULT_STRIP_QUALITY: u8 = 50;

/// Extensions we recognise on read. Order is the lookup priority — we
/// probe newest-first because most libraries that have *any* file at all
/// will have it in the format their last regen used. Add new formats here
/// (and to [`ThumbFormat`]) when extending support.
const KNOWN_EXTS: &[&str] = &["webp", "jpg", "png"];

/// Reserved subdirectory under `thumbs/` that holds downloaded provider
/// cover artifacts (`thumbs/issues/{issue_id}/covers/{cover_id}.{ext}`,
/// see `metadata::writers::cover_rel_path`). It is NOT an issue-id-named
/// artifact dir, so the per-issue enumerators below must skip it — the
/// orphan sweep otherwise reads `issues` as a (non-existent) issue id and
/// `remove_dir_all`s the whole downloaded-cover tree.
const VARIANT_COVERS_ROOT: &str = "issues";

/// Variant of thumbnail to generate / serve. New variants slot in without
/// touching call sites — `path_for` and `generate` dispatch on this enum.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Variant {
    Cover,
    /// Half-width cover for `srcset` (audit G9). Same source page + filter +
    /// quality as `Cover`, resized to `COVER_SMALL_WIDTH`.
    CoverSmall,
    Strip,
}

impl Variant {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "cover" => Some(Self::Cover),
            "cover_small" => Some(Self::CoverSmall),
            "strip" => Some(Self::Strip),
            _ => None,
        }
    }

    fn max_width(self) -> u32 {
        match self {
            Self::Cover => COVER_MAX_WIDTH,
            Self::CoverSmall => COVER_SMALL_WIDTH,
            Self::Strip => STRIP_MAX_WIDTH,
        }
    }
    fn filter(self) -> FirFilter {
        match self {
            Self::Cover | Self::CoverSmall => COVER_FILTER,
            Self::Strip => STRIP_FILTER,
        }
    }
    /// Stable string for use in tracing fields (the `FirFilter` enum doesn't
    /// implement Display).
    fn filter_name(self) -> &'static str {
        match self {
            Self::Cover | Self::CoverSmall => "lanczos3",
            Self::Strip => "bilinear",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ThumbnailQuality {
    cover: u8,
    strip: u8,
}

impl ThumbnailQuality {
    pub fn new(cover: i32, strip: i32) -> Self {
        Self {
            cover: cover.clamp(0, 100) as u8,
            strip: strip.clamp(0, 100) as u8,
        }
    }

    fn for_variant(self, variant: Variant) -> u8 {
        match variant {
            Variant::Cover | Variant::CoverSmall => self.cover,
            Variant::Strip => self.strip,
        }
    }
}

impl Default for ThumbnailQuality {
    fn default() -> Self {
        Self {
            cover: DEFAULT_COVER_QUALITY,
            strip: DEFAULT_STRIP_QUALITY,
        }
    }
}

/// Encode format for a generated thumbnail. Per-library setting; the
/// admin tab on the libraries dashboard exposes the choice.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThumbFormat {
    #[default]
    Webp,
    Jpeg,
    Png,
}

impl ThumbFormat {
    pub fn parse(s: &str) -> Option<Self> {
        match s {
            "webp" => Some(Self::Webp),
            "jpeg" | "jpg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            _ => None,
        }
    }

    /// Wire form (db column + API). Always lowercase, no aliases.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Jpeg => "jpeg",
            Self::Png => "png",
        }
    }

    /// File extension on disk (no leading dot).
    pub fn ext(self) -> &'static str {
        match self {
            Self::Webp => "webp",
            Self::Jpeg => "jpg",
            Self::Png => "png",
        }
    }

    /// HTTP `Content-Type` value for this format.
    pub fn mime(self) -> &'static str {
        match self {
            Self::Webp => "image/webp",
            Self::Jpeg => "image/jpeg",
            Self::Png => "image/png",
        }
    }

    /// Resolve a file's format from its extension (case-insensitive). Used
    /// by the HTTP handler so served bytes carry the right `Content-Type`
    /// regardless of which format the file was encoded as.
    pub fn from_ext(ext: &str) -> Option<Self> {
        match ext.to_ascii_lowercase().as_str() {
            "webp" => Some(Self::Webp),
            "jpg" | "jpeg" => Some(Self::Jpeg),
            "png" => Some(Self::Png),
            _ => None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
pub enum ThumbError {
    #[error("archive error: {0}")]
    Archive(#[from] ArchiveError),
    #[error("page index out of range")]
    PageOutOfRange,
    #[error("decode failed: {0}")]
    Decode(String),
    #[error("encode failed: {0}")]
    Encode(String),
    #[error("io: {0}")]
    Io(#[from] std::io::Error),
}

fn thumbs_root(data_dir: &Path) -> PathBuf {
    data_dir.join("thumbs")
}

/// Disk path the cover thumbnail will be *written* to for the given format.
/// For reads, prefer [`find_existing_cover`] which probes all known
/// extensions in case the library's format setting changed since the last
/// generation.
pub fn cover_path(data_dir: &Path, issue_id: &str, format: ThumbFormat) -> PathBuf {
    thumbs_root(data_dir).join(format!("{issue_id}.{}", format.ext()))
}

/// Disk path for the small (`@sm`) cover variant (audit G9). A sibling of
/// `cover_path` so the read-side format probe stays a single directory
/// listing; the `@` keeps it from colliding with any real issue id.
pub fn cover_small_path(data_dir: &Path, issue_id: &str, format: ThumbFormat) -> PathBuf {
    thumbs_root(data_dir).join(format!("{issue_id}@sm.{}", format.ext()))
}

/// Disk path the per-page strip thumbnail will be *written* to. Strip
/// thumbs live in a per-issue subdirectory to keep the top-level
/// `thumbs/` dir from ballooning into hundreds of thousands of entries.
pub fn strip_path(
    data_dir: &Path,
    issue_id: &str,
    page_index: usize,
    format: ThumbFormat,
) -> PathBuf {
    thumbs_root(data_dir)
        .join(issue_id)
        .join("s")
        .join(format!("{page_index}.{}", format.ext()))
}

/// Backwards-compat dispatcher. The legacy `thumb_path` API hard-coded
/// "page 0 = cover, anything else = per-page". Used by the inline-fallback
/// HTTP handler to write a freshly-generated thumb in the library's
/// configured format.
pub fn thumb_path(
    data_dir: &Path,
    issue_id: &str,
    page_index: usize,
    format: ThumbFormat,
) -> PathBuf {
    if page_index == 0 {
        cover_path(data_dir, issue_id, format)
    } else {
        strip_path(data_dir, issue_id, page_index, format)
    }
}

/// Disk path for any (variant, page) pair as written by the encoder.
pub fn variant_path(
    data_dir: &Path,
    issue_id: &str,
    variant: Variant,
    page_index: usize,
    format: ThumbFormat,
) -> PathBuf {
    match variant {
        Variant::Cover => cover_path(data_dir, issue_id, format),
        Variant::CoverSmall => cover_small_path(data_dir, issue_id, format),
        Variant::Strip => strip_path(data_dir, issue_id, page_index, format),
    }
}

/// Per-issue thumbnail directory. Used by cleanup hooks (M5).
pub fn issue_thumbs_dir(data_dir: &Path, issue_id: &str) -> PathBuf {
    thumbs_root(data_dir).join(issue_id)
}

/// Find an existing on-disk cover regardless of format. Probes
/// `<issue_id>.<ext>` for each known extension and returns the first hit.
/// Returns `None` if no cover exists in any format.
pub fn find_existing_cover(data_dir: &Path, issue_id: &str) -> Option<PathBuf> {
    for ext in KNOWN_EXTS {
        let p = thumbs_root(data_dir).join(format!("{issue_id}.{ext}"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Find an existing small (`@sm`) cover variant regardless of format (G9).
pub fn find_existing_cover_small(data_dir: &Path, issue_id: &str) -> Option<PathBuf> {
    for ext in KNOWN_EXTS {
        let p = thumbs_root(data_dir).join(format!("{issue_id}@sm.{ext}"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Find an existing strip thumb regardless of format.
pub fn find_existing_strip(data_dir: &Path, issue_id: &str, page_index: usize) -> Option<PathBuf> {
    let dir = thumbs_root(data_dir).join(issue_id).join("s");
    for ext in KNOWN_EXTS {
        let p = dir.join(format!("{page_index}.{ext}"));
        if p.exists() {
            return Some(p);
        }
    }
    None
}

/// Count existing per-page strip thumbnails for an issue, regardless of
/// format. If multiple formats exist for the same page, it still counts as
/// one generated page.
pub fn count_existing_strips(data_dir: &Path, issue_id: &str) -> Result<usize, std::io::Error> {
    let dir = thumbs_root(data_dir).join(issue_id).join("s");
    if !dir.exists() {
        return Ok(0);
    }
    let mut pages = std::collections::HashSet::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        if !entry.file_type()?.is_file() {
            continue;
        }
        let name = entry.file_name();
        let Some(name) = name.to_str() else { continue };
        let Some((stem, ext)) = name.rsplit_once('.') else {
            continue;
        };
        if KNOWN_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext)) && stem.parse::<usize>().is_ok() {
            pages.insert(stem.to_owned());
        }
    }
    Ok(pages.len())
}

/// Find an existing variant on disk regardless of format.
pub fn find_existing_variant(
    data_dir: &Path,
    issue_id: &str,
    variant: Variant,
    page_index: usize,
) -> Option<PathBuf> {
    match variant {
        Variant::Cover => find_existing_cover(data_dir, issue_id),
        Variant::CoverSmall => find_existing_cover_small(data_dir, issue_id),
        Variant::Strip => find_existing_strip(data_dir, issue_id, page_index),
    }
}

/// Best-effort wipe of an issue's cover thumbnail across every known
/// extension. Leaves the per-issue strip subtree intact — useful for
/// "regenerate cover only" admin flows that shouldn't throw away strip
/// work the user just paid to encode.
pub fn wipe_issue_cover(data_dir: &Path, issue_id: &str) {
    for ext in KNOWN_EXTS {
        for name in [format!("{issue_id}.{ext}"), format!("{issue_id}@sm.{ext}")] {
            let cover = thumbs_root(data_dir).join(name);
            if cover.exists()
                && let Err(e) = fs::remove_file(&cover)
            {
                tracing::warn!(path = %cover.display(), error = %e, "wipe cover failed");
            }
        }
    }
}

/// Best-effort wipe of an issue's per-page strip thumbnails (the
/// `<issue_id>/s/` subtree). Leaves the cover file at the thumbs root
/// untouched — used by "force recreate page thumbnails" flows that
/// shouldn't disturb the cover.
pub fn wipe_issue_strips(data_dir: &Path, issue_id: &str) {
    let dir = thumbs_root(data_dir).join(issue_id).join("s");
    if dir.exists()
        && let Err(e) = fs::remove_dir_all(&dir)
    {
        tracing::warn!(path = %dir.display(), error = %e, "wipe issue strips failed");
    }
}

/// Best-effort wipe of an issue's on-disk thumbnails (cover + strip dir),
/// across every known extension. Used by removal-confirmation, library
/// deletion, the orphan sweep, and the admin force-recreate / delete-all
/// flows. Errors are logged but never returned — thumbnails are
/// recoverable; the caller's primary action shouldn't fail because we
/// couldn't unlink a stale file.
pub fn wipe_issue_thumbs(data_dir: &Path, issue_id: &str) {
    wipe_issue_cover(data_dir, issue_id);
    let dir = issue_thumbs_dir(data_dir, issue_id);
    if dir.exists()
        && let Err(e) = fs::remove_dir_all(&dir)
    {
        tracing::warn!(path = %dir.display(), error = %e, "wipe issue dir failed");
    }
}

/// Enumerate issue ids that have on-disk thumbnails. Used by the orphan
/// sweep to cross-reference against the DB. Looks at both top-level cover
/// files (any known ext) and per-issue subdirs.
pub fn list_issues_on_disk(
    data_dir: &Path,
) -> Result<std::collections::HashSet<String>, std::io::Error> {
    let root = thumbs_root(data_dir);
    let mut out = std::collections::HashSet::new();
    if !root.exists() {
        return Ok(out);
    }
    for entry in fs::read_dir(&root)? {
        let Ok(entry) = entry else { continue };
        let name = entry.file_name();
        let s = match name.to_str() {
            Some(s) => s,
            None => continue,
        };
        let ft = match entry.file_type() {
            Ok(t) => t,
            Err(_) => continue,
        };
        if ft.is_file() {
            // <id>.<ext> — strip extension and keep the stem if recognized.
            if let Some((stem, ext)) = s.rsplit_once('.')
                && KNOWN_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext))
            {
                out.insert(stem.to_owned());
            }
        } else if ft.is_dir() {
            // `thumbs/issues/` is the downloaded-cover tree, not a
            // per-issue artifact dir — skip it so the sweep never treats
            // `issues` as an issue id and wipes every variant cover.
            if s == VARIANT_COVERS_ROOT {
                continue;
            }
            out.insert(s.to_owned());
        }
    }
    Ok(out)
}

/// Enumerate issue ids that have on-disk downloaded provider covers
/// (`thumbs/issues/{issue_id}/`). Companion to [`list_issues_on_disk`]
/// for the orphan sweep's variant-cover pass.
pub fn list_variant_cover_issues_on_disk(
    data_dir: &Path,
) -> Result<std::collections::HashSet<String>, std::io::Error> {
    let root = thumbs_root(data_dir).join(VARIANT_COVERS_ROOT);
    let mut out = std::collections::HashSet::new();
    if !root.exists() {
        return Ok(out);
    }
    for entry in fs::read_dir(&root)? {
        let Ok(entry) = entry else { continue };
        let Ok(ft) = entry.file_type() else { continue };
        if !ft.is_dir() {
            continue;
        }
        if let Some(s) = entry.file_name().to_str() {
            out.insert(s.to_owned());
        }
    }
    Ok(out)
}

/// Best-effort wipe of an issue's downloaded provider covers
/// (`thumbs/issues/{issue_id}/`). Used by the orphan sweep to reclaim
/// covers belonging to issues that are no longer active. Errors are
/// logged, never returned.
pub fn wipe_issue_variant_covers(data_dir: &Path, issue_id: &str) {
    let dir = thumbs_root(data_dir)
        .join(VARIANT_COVERS_ROOT)
        .join(issue_id);
    if dir.exists()
        && let Err(e) = fs::remove_dir_all(&dir)
    {
        tracing::warn!(path = %dir.display(), error = %e, "wipe variant covers failed");
    }
}

// ─────────────────────────────────────────────────────────────────
// Byte budget + `folio_thumbs_bytes` gauge (WP-3.8, audit OP-5).
// ─────────────────────────────────────────────────────────────────

/// Prometheus gauge: total bytes under `data_dir/thumbs/` (generated
/// covers + strips + downloaded provider covers), refreshed by every
/// [`thumbs_budget_sweep`].
pub const THUMBS_BYTES_GAUGE: &str = "folio_thumbs_bytes";
/// Prometheus counter: generated thumbnail files evicted to honor the
/// `cache.thumbs_budget_mb` byte budget.
pub const THUMBS_EVICTED_COUNTER: &str = "folio_thumbs_evicted_files_total";

/// Outcome of one [`thumbs_budget_sweep`].
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct ThumbsBudgetSweep {
    /// Bytes on disk under `thumbs/` before eviction.
    pub total_before: u64,
    /// Bytes on disk under `thumbs/` after eviction (the gauge value).
    pub total_after: u64,
    /// Bytes under `thumbs/issues/` — downloaded provider covers. Counted
    /// in the totals but never evicted: they are not regenerable locally.
    pub protected_bytes: u64,
    pub evicted_files: u64,
    pub evicted_bytes: u64,
}

/// Eviction tier. Strips go first (a reader re-renders a missing one
/// inline and the catchup job refills the rest), then covers.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum EvictTier {
    Strip,
    Cover,
}

type EvictCandidate = (EvictTier, std::time::SystemTime, u64, PathBuf);

fn is_thumb_file(name: &str) -> bool {
    name.rsplit_once('.')
        .is_some_and(|(_, ext)| KNOWN_EXTS.iter().any(|e| e.eq_ignore_ascii_case(ext)))
}

fn walk_sum(dir: &Path) -> u64 {
    let Ok(rd) = fs::read_dir(dir) else { return 0 };
    let mut total = 0u64;
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        if ft.is_dir() {
            total += walk_sum(&entry.path());
        } else if ft.is_file() {
            total += entry.metadata().map(|m| m.len()).unwrap_or(0);
        }
    }
    total
}

/// Collect every generated artifact under an issue dir (`thumbs/{id}/…`;
/// strips live at `s/`). Adds every file's size to `total`, but only
/// finished thumbnails become eviction candidates.
fn walk_generated(dir: &Path, out: &mut Vec<EvictCandidate>, total: &mut u64) {
    let Ok(rd) = fs::read_dir(dir) else { return };
    for entry in rd.flatten() {
        let Ok(ft) = entry.file_type() else { continue };
        let path = entry.path();
        if ft.is_dir() {
            walk_generated(&path, out, total);
            continue;
        }
        if !ft.is_file() {
            continue;
        }
        let Ok(meta) = entry.metadata() else { continue };
        *total += meta.len();
        // An in-flight temp file from a concurrent encoder must never be
        // pulled out from under it — only known thumbnail extensions.
        if entry.file_name().to_str().is_some_and(is_thumb_file) {
            out.push((
                EvictTier::Strip,
                meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                meta.len(),
                path,
            ));
        }
    }
}

/// Walk `data_dir/thumbs/`, publish [`THUMBS_BYTES_GAUGE`], and — when
/// `budget_bytes > 0` and the total exceeds it — delete generated
/// thumbnails oldest-mtime first (strips before covers) until the total is
/// ≤ 90% of the budget (hysteresis, mirroring the page-variant cache in
/// [`crate::library::page_variants`]). Reads bump mtime via
/// [`touch_if_stale`], so mtime order approximates least-recently-used.
///
/// Evicted artifacts are regenerated on demand: the thumbnail handler
/// renders a missing cover/strip inline and enqueues the strip catchup.
/// Downloaded provider covers (`thumbs/issues/`) count toward the gauge but
/// are never evicted.
pub fn thumbs_budget_sweep(
    data_dir: &Path,
    budget_bytes: u64,
) -> std::io::Result<ThumbsBudgetSweep> {
    let root = thumbs_root(data_dir);
    let mut out = ThumbsBudgetSweep::default();
    if !root.exists() {
        metrics::gauge!(THUMBS_BYTES_GAUGE).set(0.0);
        return Ok(out);
    }
    let mut files: Vec<EvictCandidate> = Vec::new();
    let mut total = 0u64;
    let mut issue_dirs: Vec<PathBuf> = Vec::new();
    for entry in fs::read_dir(&root)? {
        let Ok(entry) = entry else { continue };
        let Ok(ft) = entry.file_type() else { continue };
        let path = entry.path();
        if ft.is_dir() {
            if entry.file_name() == VARIANT_COVERS_ROOT {
                out.protected_bytes = walk_sum(&path);
                total += out.protected_bytes;
            } else {
                walk_generated(&path, &mut files, &mut total);
                issue_dirs.push(path);
            }
        } else if ft.is_file() {
            let Ok(meta) = entry.metadata() else { continue };
            total += meta.len();
            if entry.file_name().to_str().is_some_and(is_thumb_file) {
                files.push((
                    EvictTier::Cover,
                    meta.modified().unwrap_or(std::time::SystemTime::UNIX_EPOCH),
                    meta.len(),
                    path,
                ));
            }
        }
    }
    out.total_before = total;

    if budget_bytes > 0 && total > budget_bytes {
        let target = budget_bytes.saturating_mul(9) / 10;
        files.sort_by_key(|(tier, mtime, _, _)| (*tier, *mtime));
        for (_, _, size, path) in files {
            if total - out.evicted_bytes <= target {
                break;
            }
            if fs::remove_file(&path).is_ok() {
                out.evicted_bytes += size;
                out.evicted_files += 1;
            }
        }
        // Prune per-issue dirs the eviction emptied (`{id}/s/` then `{id}/`);
        // `remove_dir` fails harmlessly on a non-empty dir.
        if out.evicted_files > 0 {
            for dir in &issue_dirs {
                let _ = fs::remove_dir(dir.join("s"));
                let _ = fs::remove_dir(dir);
            }
            metrics::counter!(THUMBS_EVICTED_COUNTER).increment(out.evicted_files);
            tracing::info!(
                evicted_files = out.evicted_files,
                evicted_bytes = out.evicted_bytes,
                total_before = total,
                budget = budget_bytes,
                "thumbnail budget sweep evicted generated thumbnails"
            );
        }
    }
    out.total_after = total - out.evicted_bytes;
    metrics::gauge!(THUMBS_BYTES_GAUGE).set(out.total_after as f64);
    Ok(out)
}

/// One budget sweep at a time per process.
static THUMBS_SWEEP_RUNNING: std::sync::atomic::AtomicBool =
    std::sync::atomic::AtomicBool::new(false);
/// Unix seconds of the last write-triggered sweep (throttle).
static THUMBS_SWEEP_LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Minimum spacing between write-triggered sweeps. A scan's thumbnail
/// burst writes thousands of files; walking the tree after each would cost
/// more than the budget saves. The hourly scheduled sweep is the backstop.
const WRITE_TRIGGER_MIN_INTERVAL_SECS: u64 = 300;

/// Fire-and-forget budget enforcement after thumbnail writes. No-op when
/// the budget is off (`0`), a sweep is already running, or one ran within
/// the last [`WRITE_TRIGGER_MIN_INTERVAL_SECS`].
pub fn spawn_budget_sweep_if_needed(data_dir: PathBuf, budget_bytes: u64) {
    use std::sync::atomic::Ordering;
    if budget_bytes == 0 {
        return;
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    if now.saturating_sub(THUMBS_SWEEP_LAST.load(Ordering::Acquire))
        < WRITE_TRIGGER_MIN_INTERVAL_SECS
    {
        return;
    }
    if THUMBS_SWEEP_RUNNING.swap(true, Ordering::AcqRel) {
        return;
    }
    THUMBS_SWEEP_LAST.store(now, Ordering::Release);
    tokio::task::spawn_blocking(move || {
        let result = thumbs_budget_sweep(&data_dir, budget_bytes);
        THUMBS_SWEEP_RUNNING.store(false, Ordering::Release);
        if let Err(e) = result {
            tracing::warn!(error = %e, "thumbnail budget sweep failed");
        }
    });
}

/// How stale a served thumbnail's mtime may get before a read bumps it.
/// Coarse on purpose: LRU only needs hour-scale ordering, and this keeps a
/// hot grid from issuing a metadata write per request.
const TOUCH_STALE_AFTER: std::time::Duration = std::time::Duration::from_secs(3600);

/// Bump a served thumbnail's mtime when it is older than
/// [`TOUCH_STALE_AFTER`], so the budget sweep sees recently-read files as
/// recently used (atime is unreliable on `noatime` mounts). Best-effort.
pub fn touch_if_stale(path: &Path) {
    let now = std::time::SystemTime::now();
    let stale = fs::metadata(path)
        .and_then(|m| m.modified())
        .is_ok_and(|m| {
            now.duration_since(m)
                .is_ok_and(|age| age > TOUCH_STALE_AFTER)
        });
    if stale && let Ok(f) = fs::File::options().append(true).open(path) {
        let _ = f.set_times(fs::FileTimes::new().set_modified(now));
    }
}

/// Generate the cover thumbnail. Idempotent — no-op if a file at the
/// target format already exists. `front_side` picks the half of a
/// wraparound cover page to keep (see [`front_cover_crop`]).
pub fn generate_cover(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    format: ThumbFormat,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    generate(
        data_dir,
        archive,
        issue_id,
        Variant::Cover,
        0,
        format,
        front_side,
    )
}

/// Generate a thumbnail for the page at `page_index` (0-based). Idempotent.
/// Legacy entry point used by the inline HTTP fallback — equivalent to
/// `generate(.., Cover, 0, format)` for n=0 and `generate(.., Strip, n,
/// format)` otherwise.
pub fn generate_page_thumb(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    page_index: usize,
    format: ThumbFormat,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    let variant = if page_index == 0 {
        Variant::Cover
    } else {
        Variant::Strip
    };
    generate(
        data_dir, archive, issue_id, variant, page_index, format, front_side,
    )
}

/// Generate one (variant, page) thumbnail at the requested format.
/// Idempotent — returns `Ok(path)` without re-encoding if a file at the
/// target *format* already exists. A file in a *different* format does not
/// satisfy the request, so callers can switch formats by writing the new
/// extension alongside the old (or wiping first via the admin
/// force-recreate flow — preferred since old files would otherwise leak).
///
/// `front_side` only matters for the cover variants; strips always keep
/// the whole page (the reader's page-strip shows spreads at double width).
pub fn generate(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    variant: Variant,
    page_index: usize,
    format: ThumbFormat,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    generate_with_quality(
        data_dir,
        archive,
        issue_id,
        variant,
        page_index,
        format,
        ThumbnailQuality::default(),
        front_side,
    )
}

#[allow(clippy::too_many_arguments)]
pub fn generate_with_quality(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    variant: Variant,
    page_index: usize,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    let out = variant_path(data_dir, issue_id, variant, page_index, format);
    if out.exists() {
        return Ok(out);
    }
    let bytes = read_page_bytes(archive, page_index)?;
    generate_from_bytes(
        data_dir, &bytes, issue_id, variant, page_index, format, quality, front_side,
    )
}

/// The encoded bytes of one page. Split from [`generate_from_bytes`] so a
/// caller that shares the archive reader can let go of it before the slow
/// part: decoding under the lock made one issue's thumbnails, and its page
/// reads, wait for each other.
pub fn read_page_bytes(
    archive: &mut dyn ComicArchive,
    page_index: usize,
) -> Result<Vec<u8>, ThumbError> {
    let name = archive
        .pages()
        .get(page_index)
        .map(|entry| entry.name.clone())
        .ok_or(ThumbError::PageOutOfRange)?;
    Ok(archive.read_entry_bytes(&name)?)
}

/// [`generate_with_quality`] from bytes already read.
#[allow(clippy::too_many_arguments)]
pub fn generate_from_bytes(
    data_dir: &Path,
    bytes: &[u8],
    issue_id: &str,
    variant: Variant,
    page_index: usize,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    let out = variant_path(data_dir, issue_id, variant, page_index, format);
    if out.exists() {
        return Ok(out);
    }
    let img = decode_bytes(bytes)?;
    encode_variant_to_disk(&out, &img, variant, format, quality, Some(front_side))
}

/// Read a page's bytes from the archive and decode into a `DynamicImage`.
/// Pulled out so `generate_all` can decode page 0 once and reuse it for
/// both cover and strip — the two variants only differ in resize/encode
/// parameters, not in the source pixels.
///
/// Public so the post-scan worker can share one decode between the
/// thumbnail encoder and the cover-pHash writer: hashing the source
/// archive bytes (not the re-encoded WebP thumbnail) is what keeps
/// us on the same Hamming distribution ComicTagger's matcher
/// constants are calibrated against.
pub fn decode_page(
    archive: &mut dyn ComicArchive,
    page_index: usize,
) -> Result<DynamicImage, ThumbError> {
    let entry = archive
        .pages()
        .get(page_index)
        .copied()
        .cloned()
        .ok_or(ThumbError::PageOutOfRange)?;
    decode_entry(archive, &entry)
}

/// Encode a cover thumbnail from a *pre-decoded* page image. Used by
/// the post-scan worker after it has already decoded the cover page
/// for hashing — avoids a second decode of the same archive bytes.
/// Idempotent: no-op when the target file already exists in the
/// requested format.
///
/// The worker passes the image it already ran through
/// [`front_cover_crop`] (so the hash and the thumbnail see identical
/// pixels); the crop inside the encoder is then a no-op. Passing the
/// full wraparound page works too — it gets cropped here.
pub fn encode_cover_from_image(
    data_dir: &Path,
    issue_id: &str,
    page_index: usize,
    img: &DynamicImage,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    let out = variant_path(data_dir, issue_id, Variant::Cover, page_index, format);
    if out.exists() {
        return Ok(out);
    }
    encode_variant_to_disk(&out, img, Variant::Cover, format, quality, Some(front_side))
}

/// Encode the small (`@sm`) cover variant from a *pre-decoded* page image
/// (audit G9). Called by the post-scan worker right after the full cover,
/// reusing the same decode. Idempotent — no-op when the `@sm` file already
/// exists in the requested format.
pub fn encode_cover_small_from_image(
    data_dir: &Path,
    issue_id: &str,
    img: &DynamicImage,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    let out = cover_small_path(data_dir, issue_id, format);
    if out.exists() {
        return Ok(out);
    }
    encode_variant_to_disk(
        &out,
        img,
        Variant::CoverSmall,
        format,
        quality,
        Some(front_side),
    )
}

/// Bytes of the issue's admin-chosen cover ("Use as cover" on a provider
/// variant, [`crate::metadata::writers::user_primary_cover`]) when its file
/// is stored. The cover thumbnail renders from these instead of the
/// archive's cover page, so cards, the issue header and OPDS follow the
/// pick. `None` = the archive page (no pick, or its file is missing).
pub async fn chosen_cover_bytes<C: sea_orm::ConnectionTrait>(
    db: &C,
    data_dir: &Path,
    issue_id: &str,
) -> Option<Vec<u8>> {
    let row = match crate::metadata::writers::user_primary_cover(db, issue_id).await {
        Ok(row) => row?,
        Err(e) => {
            tracing::warn!(issue_id, error = %e, "chosen cover lookup failed; using the archive page");
            return None;
        }
    };
    match tokio::fs::read(data_dir.join(&row.local_path)).await {
        Ok(bytes) => Some(bytes),
        Err(e) => {
            tracing::warn!(issue_id, error = %e, "chosen cover file unreadable; using the archive page");
            None
        }
    }
}

/// Encode the cover (or `@sm` cover) thumbnail from an admin-chosen cover
/// image ([`chosen_cover_bytes`]) instead of an archive page. Same encoder,
/// size and front-half crop rule as the archive path; idempotent like
/// [`encode_cover_from_image`].
#[allow(clippy::too_many_arguments)]
pub fn encode_chosen_cover(
    data_dir: &Path,
    issue_id: &str,
    page_index: usize,
    bytes: &[u8],
    variant: Variant,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: FrontCoverSide,
) -> Result<PathBuf, ThumbError> {
    let img = crate::util::image_decode::decode_limited(bytes)
        .map_err(|e| ThumbError::Decode(e.to_string()))?;
    match variant {
        Variant::CoverSmall => {
            encode_cover_small_from_image(data_dir, issue_id, &img, format, quality, front_side)
        }
        _ => encode_cover_from_image(
            data_dir, issue_id, page_index, &img, format, quality, front_side,
        ),
    }
}

/// Generate the small (`@sm`) cover by downscaling the issue's *existing*
/// full cover on disk — no archive access (audit G9 backfill). The `@sm` is
/// written in the same format as the full cover it derives from (so the read
/// path stays format-agnostic), at the default cover quality. Returns
/// `Ok(None)` when the `@sm` already exists or the issue has no full cover yet
/// (nothing to derive from); `Ok(Some(path))` when one was written.
pub fn generate_cover_small_from_existing(
    data_dir: &Path,
    issue_id: &str,
) -> Result<Option<PathBuf>, ThumbError> {
    if find_existing_cover_small(data_dir, issue_id).is_some() {
        return Ok(None);
    }
    let Some(full) = find_existing_cover(data_dir, issue_id) else {
        return Ok(None);
    };
    let format = full
        .extension()
        .and_then(|e| e.to_str())
        .and_then(ThumbFormat::parse)
        .unwrap_or_default();
    let bytes = fs::read(&full)?;
    let img = decode_bytes(&bytes)?;
    let out = cover_small_path(data_dir, issue_id, format);
    // No crop: the `@sm` must be a pure downscale of whatever the full
    // cover on disk is. A pre-v5 uncropped wraparound stays consistent
    // between the two `srcset` steps until the catchup sweep regenerates
    // both from the archive.
    encode_variant_to_disk(
        &out,
        &img,
        Variant::CoverSmall,
        format,
        ThumbnailQuality::default(),
        None,
    )
    .map(Some)
}

fn decode_entry(
    archive: &mut dyn ComicArchive,
    entry: &ArchiveEntry,
) -> Result<DynamicImage, ThumbError> {
    let bytes = archive.read_entry_bytes(&entry.name)?;
    decode_bytes(&bytes)
}

/// Decode an in-memory page payload. Lifted out of `decode_entry` so the
/// parallel strip pipeline can run decode on a worker thread without
/// holding the (non-Sync) archive handle.
fn decode_bytes(bytes: &[u8]) -> Result<DynamicImage, ThumbError> {
    let _span = tracing::trace_span!("thumb.decode", bytes = bytes.len()).entered();
    crate::util::image_decode::decode_limited(bytes).map_err(|e| ThumbError::Decode(e.to_string()))
}

/// SIMD-accelerated downscale using `fast_image_resize`. Input is converted
/// to RGBA8 once (covers any source pixel layout `image` produces) and the
/// output is returned as raw RGBA8 bytes that the encoders consume directly
/// — skipping the `RgbaImage` wrapper / re-conversion the encoders would
/// otherwise force on us.
///
/// Returns `Ok(None)` when the source already fits under `max_w`; callers
/// fall back to the un-resized RGBA8 buffer in that case to avoid a
/// pointless copy.
fn resize_rgba(
    src: &image::RgbaImage,
    max_w: u32,
    filter: FirFilter,
) -> Result<Option<(Vec<u8>, u32, u32)>, ThumbError> {
    let (w, h) = (src.width(), src.height());
    if w <= max_w {
        return Ok(None);
    }
    let new_h = ((h as f32) * (max_w as f32 / w as f32)).round().max(1.0) as u32;
    let _span = tracing::trace_span!(
        "thumb.resize",
        from_w = w,
        from_h = h,
        to_w = max_w,
        to_h = new_h,
    )
    .entered();
    let src_ref = FirImageRef::new(w, h, src.as_raw(), PixelType::U8x4)
        .map_err(|e| ThumbError::Encode(format!("fir src: {e}")))?;
    let mut dst = FirImage::new(max_w, new_h, PixelType::U8x4);
    let mut resizer = Resizer::new();
    resizer
        .resize(
            &src_ref,
            &mut dst,
            &ResizeOptions::new().resize_alg(ResizeAlg::Convolution(filter)),
        )
        .map_err(|e| ThumbError::Encode(format!("fir resize: {e}")))?;
    Ok(Some((dst.into_vec(), max_w, new_h)))
}

/// Resize a decoded image to the variant's max width and write it to
/// `out` in `format` via tmp-then-rename. Returns the final path.
///
/// `front_side` = `Some(side)` applies [`front_cover_crop`] first — only
/// for the cover variants, and only when the page is a wraparound
/// spread. `None` (strips, the `@sm`-from-existing backfill) encodes the
/// page as-is.
fn encode_variant_to_disk(
    out: &Path,
    img: &DynamicImage,
    variant: Variant,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: Option<FrontCoverSide>,
) -> Result<PathBuf, ThumbError> {
    fs::create_dir_all(out.parent().expect("thumbs dir parent"))?;

    let cropped;
    let img = match front_side {
        Some(side) if matches!(variant, Variant::Cover | Variant::CoverSmall) => {
            match front_cover_crop(img, side) {
                Some(c) => {
                    tracing::debug!(
                        side = side.as_str(),
                        from_w = img.width(),
                        to_w = c.width(),
                        "thumb.cover: wraparound cropped to front half"
                    );
                    cropped = c;
                    &cropped
                }
                None => img,
            }
        }
        _ => img,
    };

    let (w, h) = img.dimensions();
    let max_w = variant.max_width();
    // Fast SIMD path: convert once to RGBA8, hand the bytes to fir, and
    // feed the same byte buffer straight to the encoder. The old `image`
    // resize was scalar Lanczos3 — typically the dominant cost for cover
    // generation on a 3000×2000 page.
    let src_rgba = img.to_rgba8();
    let (rgba_bytes, rw, rh) = match resize_rgba(&src_rgba, max_w, variant.filter())? {
        Some(resized) => resized,
        None => (src_rgba.into_raw(), w, h),
    };

    let quality = quality.for_variant(variant);
    let _span = tracing::trace_span!(
        "thumb.encode",
        format = format.as_str(),
        quality,
        w = rw,
        h = rh,
        filter = variant.filter_name(),
    )
    .entered();

    let buf: Vec<u8> = match format {
        ThumbFormat::Webp => {
            // libwebp via the `webp` crate. The `image` 0.25 codec was
            // lossless-only and produced files 5-10× larger at the same
            // visual quality; this path is what `THUMBNAIL_VERSION` v2
            // signaled callers to regenerate against.
            let encoder = webp::Encoder::from_rgba(&rgba_bytes, rw, rh);
            let mem = encoder.encode(quality as f32);
            mem.to_vec()
        }
        ThumbFormat::Jpeg => {
            // JPEG: drop the alpha channel (libjpeg can't carry it
            // without breaking decoders). The cover/strip use-case is
            // RGB-only anyway — a fully transparent comic page would
            // be a content bug.
            let rgb = rgba_to_rgb(&rgba_bytes);
            let mut buf: Vec<u8> = Vec::with_capacity(64 * 1024);
            let mut cursor = Cursor::new(&mut buf);
            let enc = JpegEncoder::new_with_quality(&mut cursor, quality.max(1));
            enc.write_image(&rgb, rw, rh, image::ExtendedColorType::Rgb8)
                .map_err(|e| ThumbError::Encode(e.to_string()))?;
            buf
        }
        ThumbFormat::Png => {
            // PNG is lossless; quality() is meaningless here. Use the
            // `Fast` compression preset because PNG is the worst format
            // for this pipeline (5-10× larger than webp/jpeg) — there's
            // no payoff to spending CPU on max compression. Keep RGBA
            // so covers that use transparency around variant logos
            // round-trip correctly.
            let mut buf: Vec<u8> = Vec::with_capacity(64 * 1024);
            let mut cursor = Cursor::new(&mut buf);
            let enc = PngEncoder::new_with_quality(
                &mut cursor,
                CompressionType::Fast,
                PngFilterType::NoFilter,
            );
            enc.write_image(&rgba_bytes, rw, rh, image::ExtendedColorType::Rgba8)
                .map_err(|e| ThumbError::Encode(e.to_string()))?;
            buf
        }
    };

    let tmp = out.with_extension(format!("{}.tmp", format.ext()));
    fs::write(&tmp, &buf)?;
    fs::rename(&tmp, out)?;
    Ok(out.to_path_buf())
}

/// In-place strip-alpha conversion: copies RGB triplets out of an RGBA
/// buffer into a new vec sized for the encoder. Runs before a JPEG encode
/// since libjpeg refuses to handle a 4th channel.
fn rgba_to_rgb(rgba: &[u8]) -> Vec<u8> {
    let pixels = rgba.len() / 4;
    let mut out = Vec::with_capacity(pixels * 3);
    for chunk in rgba.as_chunks::<4>().0 {
        out.extend_from_slice(&chunk[..3]);
    }
    out
}

/// Generate every artifact for an issue: the cover plus a strip thumb for
/// each page, all in `format`. Idempotent and resilient to partial state —
/// already-generated pages (in the same format) are skipped. Returns the
/// per-page error count so the caller can surface persistent failures.
///
/// Page 0 is decoded once and used for both the cover and the strip-page-0
/// thumbnails — they share source pixels and only differ in resize/encode
/// parameters. Pages 1..N go through `generate()` which reads + decodes
/// each separately.
pub fn generate_all(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    format: ThumbFormat,
    front_side: FrontCoverSide,
) -> Result<GenerateAllOutcome, ThumbError> {
    generate_all_with_quality(
        data_dir,
        archive,
        issue_id,
        format,
        ThumbnailQuality::default(),
        front_side,
    )
}

pub fn generate_all_with_quality(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    front_side: FrontCoverSide,
) -> Result<GenerateAllOutcome, ThumbError> {
    let _span = tracing::info_span!(
        "thumb.generate_all",
        issue_id = %issue_id,
        format = format.as_str(),
    )
    .entered();

    let pages: Vec<ArchiveEntry> = archive.pages().into_iter().cloned().collect();
    let total_pages = pages.len();

    // Decode page 0 once. Both cover and strip-page-0 reuse it, skipping a
    // second zip read + decode. Skip the work entirely if both target files
    // are already on disk.
    let cover_out = variant_path(data_dir, issue_id, Variant::Cover, 0, format);
    let strip0_out = variant_path(data_dir, issue_id, Variant::Strip, 0, format);
    if !(cover_out.exists() && strip0_out.exists()) {
        let page0 = pages.first().ok_or(ThumbError::PageOutOfRange)?;
        let page0 = decode_entry(archive, page0)?;
        if !cover_out.exists() {
            encode_variant_to_disk(
                &cover_out,
                &page0,
                Variant::Cover,
                format,
                quality,
                Some(front_side),
            )?;
        }
        if !strip0_out.exists() {
            encode_variant_to_disk(&strip0_out, &page0, Variant::Strip, format, quality, None)?;
        }
    }

    // Pages 1..N: serial archive reads (handle isn't Sync), then fan out
    // decode + resize + encode + write across rayon's worker pool — in
    // batches of `THUMB_STRIP_BATCH` pages so the bytes held in memory
    // are bounded (post-audit T3.4).
    let failed = encode_strips_in_batches(archive, &pages, data_dir, issue_id, format, quality, 1);

    Ok(GenerateAllOutcome {
        total_pages,
        failed,
    })
}

/// Generate only the reader page-strip thumbnails. Used by the lazy reader
/// catchup job so scan/admin backfills do not eagerly encode every page in a
/// large library.
pub fn generate_strips(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    format: ThumbFormat,
) -> Result<GenerateAllOutcome, ThumbError> {
    generate_strips_with_quality(
        data_dir,
        archive,
        issue_id,
        format,
        ThumbnailQuality::default(),
    )
}

pub fn generate_strips_with_quality(
    data_dir: &Path,
    archive: &mut dyn ComicArchive,
    issue_id: &str,
    format: ThumbFormat,
    quality: ThumbnailQuality,
) -> Result<GenerateAllOutcome, ThumbError> {
    let _span = tracing::info_span!(
        "thumb.generate_strips",
        issue_id = %issue_id,
        format = format.as_str(),
    )
    .entered();

    let pages: Vec<ArchiveEntry> = archive.pages().into_iter().cloned().collect();
    if pages.is_empty() {
        return Err(ThumbError::PageOutOfRange);
    }

    let total_pages = pages.len();
    let failed = encode_strips_in_batches(archive, &pages, data_dir, issue_id, format, quality, 0);

    Ok(GenerateAllOutcome {
        total_pages,
        failed,
    })
}

/// Pages per read-then-encode batch of the strip pipeline (post-audit
/// T3.4). The old pipeline read *every* pending page's bytes into memory
/// before the first decode — the whole issue, 30–80 MB typically and far
/// more for high-resolution scans, per concurrently thumbnailed issue.
/// Batching bounds the retained bytes to `batch × max page size` while
/// still giving rayon a full batch to decode in parallel.
pub const THUMB_STRIP_BATCH: usize = 8;

/// Indices of the pages (from `start`) whose strip is missing, in
/// batches of at most [`THUMB_STRIP_BATCH`]. Pure, so the bound is
/// testable without an archive.
fn pending_strip_batches<E>(
    pages_len: usize,
    start: usize,
    exists: E,
    batch: usize,
) -> Vec<Vec<usize>>
where
    E: Fn(usize) -> bool,
{
    let batch = batch.max(1);
    let mut out: Vec<Vec<usize>> = Vec::new();
    for n in start..pages_len {
        if exists(n) {
            continue;
        }
        match out.last_mut() {
            Some(cur) if cur.len() < batch => cur.push(n),
            _ => out.push(vec![n]),
        }
    }
    out
}

/// Strip pipeline: for each batch of pending pages, serially read the
/// batch's bytes (the archive handle isn't `Sync`), then decode + resize +
/// encode + write the batch across rayon's pool, then drop the bytes.
/// Read errors are swallowed with a warn-level trace and the page is
/// dropped — the catchup sweep can pick it up next time. Returns the
/// per-page encode failures.
///
/// `start` lets `generate_all` skip page 0 (which it already encoded
/// inline via the cover/strip-0 shared decode path).
fn encode_strips_in_batches(
    archive: &mut dyn ComicArchive,
    pages: &[ArchiveEntry],
    data_dir: &Path,
    issue_id: &str,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    start: usize,
) -> Vec<(usize, String)> {
    let batches = pending_strip_batches(
        pages.len(),
        start,
        |n| variant_path(data_dir, issue_id, Variant::Strip, n, format).exists(),
        THUMB_STRIP_BATCH,
    );
    let mut failed = Vec::new();
    for batch in batches {
        let pending = {
            let _span = tracing::trace_span!("thumb.read_pages", count = batch.len()).entered();
            let mut pending = Vec::with_capacity(batch.len());
            for n in batch {
                match archive.read_entry_bytes(&pages[n].name) {
                    Ok(bytes) => pending.push((n, bytes)),
                    Err(e) => {
                        tracing::warn!(page = n, error = %e, "strip read failed");
                    }
                }
            }
            pending
        };
        failed.extend(parallel_encode_strips(
            data_dir, issue_id, format, quality, pending,
        ));
    }
    failed
}

/// Phase 2: rayon-parallel decode + resize + encode + atomic write. Each
/// worker is independent — decode and write to its own file via
/// tmp+rename, so there's no shared mutable state across the pool.
fn parallel_encode_strips(
    data_dir: &Path,
    issue_id: &str,
    format: ThumbFormat,
    quality: ThumbnailQuality,
    pending: Vec<(usize, Vec<u8>)>,
) -> Vec<(usize, String)> {
    if pending.is_empty() {
        return Vec::new();
    }
    let _span = tracing::trace_span!("thumb.parallel_encode", count = pending.len()).entered();
    pending
        .into_par_iter()
        .filter_map(|(n, bytes)| {
            let out = variant_path(data_dir, issue_id, Variant::Strip, n, format);
            let result = decode_bytes(&bytes).and_then(|img| {
                encode_variant_to_disk(&out, &img, Variant::Strip, format, quality, None)
            });
            match result {
                Ok(_) => None,
                Err(e) => Some((n, e.to_string())),
            }
        })
        .collect()
}

#[derive(Debug, Clone)]
pub struct GenerateAllOutcome {
    pub total_pages: usize,
    /// `(page_index, error_message)` for any per-page failures. The cover
    /// is generated up-front and propagates as `Err(_)` from `generate_all`
    /// since a missing cover is a real failure; per-page strip misses are
    /// tolerated so a single corrupt page doesn't lose every other thumb.
    pub failed: Vec<(usize, String)>,
}

#[cfg(test)]
mod budget_tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn write_aged(path: &Path, len: usize, age_secs: u64) {
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, vec![0u8; len]).unwrap();
        let t = SystemTime::now() - Duration::from_secs(age_secs);
        let f = fs::File::options().append(true).open(path).unwrap();
        f.set_times(fs::FileTimes::new().set_modified(t)).unwrap();
    }

    #[test]
    fn evicts_lru_strips_then_covers_and_never_provider_covers() {
        let dir = tempfile::tempdir().unwrap();
        let d = dir.path();
        let t = d.join("thumbs");
        // Provider cover: oldest of all, but protected.
        write_aged(&t.join("issues/a/covers/p.jpg"), 100, 9000);
        // Covers: old + fresh.
        write_aged(&t.join("a.webp"), 100, 5000);
        write_aged(&t.join("b.webp"), 100, 10);
        // Strips: fresher than the old cover, still evicted first.
        write_aged(&t.join("a/s/1.webp"), 100, 400);
        write_aged(&t.join("a/s/2.webp"), 100, 300);
        write_aged(&t.join("b/s/1.webp"), 100, 20);
        // In-flight temp file: counted, never evicted.
        write_aged(&t.join("b/s/3.webp.tmp"), 100, 99_999);

        // total 700 > budget 500 → evict down to ≤ 450.
        let out = thumbs_budget_sweep(d, 500).unwrap();
        assert_eq!(out.total_before, 700);
        assert_eq!(out.protected_bytes, 100);
        assert_eq!(out.evicted_files, 3);
        assert_eq!(out.total_after, 400);
        // All three strips go before any cover.
        assert!(!t.join("a/s/1.webp").exists());
        assert!(!t.join("a/s/2.webp").exists());
        assert!(!t.join("b/s/1.webp").exists());
        assert!(!t.join("a").exists(), "emptied issue dir pruned");
        assert!(t.join("a.webp").exists());
        assert!(t.join("b.webp").exists());
        assert!(t.join("b/s/3.webp.tmp").exists());
        assert!(t.join("issues/a/covers/p.jpg").exists());

        // Budget 0 = off: walk + gauge only.
        let out = thumbs_budget_sweep(d, 0).unwrap();
        assert_eq!(out.evicted_files, 0);
        assert_eq!(out.total_after, 400);

        // Tighter budget reaches the covers, oldest first.
        let out = thumbs_budget_sweep(d, 350).unwrap();
        assert_eq!(out.evicted_files, 1);
        assert!(!t.join("a.webp").exists(), "LRU cover evicted");
        assert!(t.join("b.webp").exists());
    }

    #[test]
    fn touch_if_stale_bumps_only_old_files() {
        let dir = tempfile::tempdir().unwrap();
        let old = dir.path().join("old.webp");
        let fresh = dir.path().join("fresh.webp");
        write_aged(&old, 1, 7200);
        write_aged(&fresh, 1, 60);
        let fresh_before = fs::metadata(&fresh).unwrap().modified().unwrap();
        touch_if_stale(&old);
        touch_if_stale(&fresh);
        let old_age = SystemTime::now()
            .duration_since(fs::metadata(&old).unwrap().modified().unwrap())
            .unwrap();
        assert!(old_age < Duration::from_secs(60), "stale file bumped");
        assert_eq!(
            fs::metadata(&fresh).unwrap().modified().unwrap(),
            fresh_before,
            "fresh file untouched"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgba};

    /// 4:3 two-page wraparound (two ≈ 0.65 pages ≈ 1.3, well under the
    /// gatefold threshold): left half red, right half blue.
    fn wraparound(w: u32, h: u32) -> DynamicImage {
        DynamicImage::ImageRgba8(ImageBuffer::from_fn(w, h, |x, _| {
            if x < w / 2 {
                Rgba([255, 0, 0, 255])
            } else {
                Rgba([0, 0, 255, 255])
            }
        }))
    }

    fn portrait(w: u32, h: u32) -> DynamicImage {
        DynamicImage::ImageRgba8(ImageBuffer::from_pixel(w, h, Rgba([0, 255, 0, 255])))
    }

    #[test]
    fn ltr_wraparound_keeps_right_half() {
        let img = wraparound(200, 150);
        let front = front_cover_crop(&img, FrontCoverSide::Right).expect("landscape crops");
        assert_eq!(front.dimensions(), (100, 150));
        let rgba = front.to_rgba8();
        assert_eq!(
            rgba.get_pixel(0, 0).0,
            [0, 0, 255, 255],
            "left edge is blue"
        );
        assert_eq!(rgba.get_pixel(99, 99).0, [0, 0, 255, 255]);
    }

    #[test]
    fn rtl_wraparound_keeps_left_half() {
        let img = wraparound(200, 150);
        let front = front_cover_crop(&img, FrontCoverSide::Left).expect("landscape crops");
        assert_eq!(front.dimensions(), (100, 150));
        assert_eq!(front.to_rgba8().get_pixel(99, 0).0, [255, 0, 0, 255]);
    }

    #[test]
    fn odd_width_crop_rounds_down_and_stays_in_bounds() {
        let img = wraparound(201, 150);
        let right = front_cover_crop(&img, FrontCoverSide::Right).unwrap();
        let left = front_cover_crop(&img, FrontCoverSide::Left).unwrap();
        assert_eq!(right.dimensions(), (100, 150));
        assert_eq!(left.dimensions(), (100, 150));
    }

    /// 3:1 page in three bands: red | green | blue.
    fn gatefold(w: u32, h: u32) -> DynamicImage {
        DynamicImage::ImageRgba8(ImageBuffer::from_fn(w, h, |x, _| match x * 3 / w {
            0 => Rgba([255, 0, 0, 255]),
            1 => Rgba([0, 255, 0, 255]),
            _ => Rgba([0, 0, 255, 255]),
        }))
    }

    #[test]
    fn gatefold_keeps_middle_third_in_both_directions() {
        // Chew #15's real dimensions: 3 × 1280-px pages.
        for side in [FrontCoverSide::Right, FrontCoverSide::Left] {
            let front = front_cover_crop(&gatefold(3840, 2004), side).expect("gatefold crops");
            assert_eq!(front.dimensions(), (1280, 2004));
            let rgba = front.to_rgba8();
            assert_eq!(rgba.get_pixel(0, 0).0, [0, 255, 0, 255], "{side:?}");
            assert_eq!(rgba.get_pixel(1279, 2003).0, [0, 255, 0, 255], "{side:?}");
        }
    }

    #[test]
    fn widest_two_panel_wraparound_still_halves() {
        // Just under the gatefold threshold: still a two-page wraparound.
        let front = front_cover_crop(&wraparound(169, 100), FrontCoverSide::Right).unwrap();
        assert_eq!(front.dimensions(), (84, 100));
    }

    #[test]
    fn whole_side_never_crops() {
        assert!(front_cover_crop(&wraparound(200, 150), FrontCoverSide::Whole).is_none());
        assert!(front_cover_crop(&gatefold(3840, 2004), FrontCoverSide::Whole).is_none());
    }

    fn page(image: i64, w: u64, h: u64) -> serde_json::Value {
        serde_json::json!({"image": image, "image_width": w, "image_height": h})
    }

    #[test]
    fn landscape_native_needs_most_measured_pages_wide() {
        // Infinite Comic: 4:3 cover and pages, one portrait ad.
        let infinite = serde_json::json!([
            page(0, 2048, 1536),
            page(1, 1000, 1515),
            page(2, 2048, 1536),
            page(3, 2048, 1536),
        ]);
        assert!(is_landscape_native(&infinite, 0));
        // Portrait book with a wraparound cover and a few spreads.
        let portrait_book = serde_json::json!([
            page(0, 2600, 2000),
            page(1, 1300, 2000),
            page(2, 2600, 2000),
            page(3, 1300, 2000),
            page(4, 1300, 2000),
        ]);
        assert!(!is_landscape_native(&portrait_book, 0));
        // Exactly half wide is not "most".
        let half = serde_json::json!([
            page(0, 2600, 2000),
            page(1, 2600, 2000),
            page(2, 1300, 2000)
        ]);
        assert!(!is_landscape_native(&half, 0));
        // The cover is excluded even when it isn't page 0.
        let cover_last = serde_json::json!([
            page(0, 1300, 2000),
            page(1, 1300, 2000),
            page(2, 2600, 2000)
        ]);
        assert!(!is_landscape_native(&cover_last, 2));
    }

    #[test]
    fn landscape_native_is_false_without_enough_dimensions() {
        assert!(!is_landscape_native(&serde_json::json!([]), 0));
        assert!(!is_landscape_native(&serde_json::json!({}), 0));
        // One measured non-cover page is not enough evidence.
        let one = serde_json::json!([page(0, 2048, 1536), page(1, 2048, 1536), {"image": 2}]);
        assert!(!is_landscape_native(&one, 0));
        let zero_h = serde_json::json!([page(0, 2048, 1536), page(1, 2048, 0), page(2, 2048, 0)]);
        assert!(!is_landscape_native(&zero_h, 0));
    }

    #[test]
    fn portrait_and_near_square_pages_are_not_cropped() {
        assert!(front_cover_crop(&portrait(65, 100), FrontCoverSide::Right).is_none());
        // Just under the spread threshold (1.2): a slightly-wide single.
        assert!(front_cover_crop(&portrait(119, 100), FrontCoverSide::Right).is_none());
        // At the threshold: treated as a spread.
        assert!(front_cover_crop(&portrait(120, 100), FrontCoverSide::Right).is_some());
        assert!(front_cover_crop(&portrait(0, 0), FrontCoverSide::Right).is_none());
    }

    #[test]
    fn cover_variants_crop_but_strips_do_not() {
        let dir = tempfile::tempdir().unwrap();
        let img = wraparound(400, 300);
        let q = ThumbnailQuality::default();
        let cover = encode_variant_to_disk(
            &dir.path().join("c.png"),
            &img,
            Variant::Cover,
            ThumbFormat::Png,
            q,
            Some(FrontCoverSide::Right),
        )
        .unwrap();
        let small = encode_variant_to_disk(
            &dir.path().join("c@sm.png"),
            &img,
            Variant::CoverSmall,
            ThumbFormat::Png,
            q,
            Some(FrontCoverSide::Right),
        )
        .unwrap();
        let strip = encode_variant_to_disk(
            &dir.path().join("s.png"),
            &img,
            Variant::Strip,
            ThumbFormat::Png,
            q,
            Some(FrontCoverSide::Right),
        )
        .unwrap();
        let dims = |p: &Path| image::open(p).unwrap().dimensions();
        assert_eq!(dims(&cover), (200, 300));
        assert_eq!(dims(&small), (200, 300));
        assert_eq!(dims(&strip), (400, 300), "strip keeps the whole spread");
        // Explicit `None` never crops, even for the cover variant.
        let raw = encode_variant_to_disk(
            &dir.path().join("raw.png"),
            &img,
            Variant::Cover,
            ThumbFormat::Png,
            q,
            None,
        )
        .unwrap();
        assert_eq!(dims(&raw), (400, 300));
    }

    #[test]
    fn front_side_resolution_chain() {
        use FrontCoverSide::{Left, Right};
        // 1. Issue-level manga flag wins over everything.
        assert_eq!(
            FrontCoverSide::resolve(Some("YesAndRightToLeft"), Some("ltr"), Some("ltr")),
            Left
        );
        // `Yes` (manga, but not RTL) does not flip the side.
        assert_eq!(
            FrontCoverSide::resolve(Some("Yes"), None, Some("ltr")),
            Right
        );
        // 2. Series override beats the library default.
        assert_eq!(
            FrontCoverSide::resolve(None, Some("rtl"), Some("ltr")),
            Left
        );
        assert_eq!(
            FrontCoverSide::resolve(None, Some("ltr"), Some("rtl")),
            Right
        );
        // 3. Library default applies when the series has no override
        //    (or an unknown value).
        assert_eq!(FrontCoverSide::resolve(None, None, Some("rtl")), Left);
        assert_eq!(
            FrontCoverSide::resolve(None, Some("weird"), Some("rtl")),
            Left
        );
        // 4. Left-to-right fallback.
        assert_eq!(FrontCoverSide::resolve(None, None, None), Right);
        assert_eq!(FrontCoverSide::default(), Right);
    }
}

#[cfg(test)]
mod strip_batch_tests {
    use super::*;

    #[test]
    fn pending_pages_are_chunked_to_the_batch_size_and_skip_existing() {
        // 20 pages, strips for 3, 4 and 11 already on disk, start at 1.
        let exists = |n: usize| matches!(n, 3 | 4 | 11);
        let batches = pending_strip_batches(20, 1, exists, THUMB_STRIP_BATCH);
        let flat: Vec<usize> = batches.iter().flatten().copied().collect();
        assert_eq!(
            flat,
            (1..20).filter(|n| !exists(*n)).collect::<Vec<_>>(),
            "every missing page exactly once, in order"
        );
        assert!(
            batches
                .iter()
                .all(|b| !b.is_empty() && b.len() <= THUMB_STRIP_BATCH),
            "{batches:?}"
        );
        // 16 missing pages → two full batches of 8: at most 8 pages' bytes
        // are ever held at once.
        assert_eq!(batches.len(), 2);
    }

    #[test]
    fn nothing_pending_means_no_batches() {
        assert!(pending_strip_batches(5, 0, |_| true, THUMB_STRIP_BATCH).is_empty());
        assert!(pending_strip_batches(0, 0, |_| false, THUMB_STRIP_BATCH).is_empty());
    }
}
