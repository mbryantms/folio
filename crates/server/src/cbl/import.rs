//! Persist a parsed CBL: write the list/entries rows + run the matcher
//! and capture the structural diff in `cbl_refresh_log`.
//!
//! Three call sites:
//!
//!   - `POST /me/cbl-lists` (handler) for first-time imports — there's
//!     no previous state, so the diff records "added: all entries".
//!   - `POST /me/cbl-lists/{id}/refresh` for manual / scheduled
//!     re-fetches — diff covers added / removed / reordered.
//!   - The post-scan rematch hook for re-resolving previously missing
//!     entries against newly-scanned issues — only the matcher runs;
//!     entries are unchanged.

use chrono::Utc;
use entity::{cbl_entry, cbl_list, cbl_refresh_log};
use parsers::cbl::ParsedCbl;
use sea_orm::{
    ActiveModelTrait, ActiveValue::Set, ColumnTrait, ConnectionTrait, EntityTrait, QueryFilter,
    QueryOrder, TransactionTrait,
};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, VecDeque};
use uuid::Uuid;

use super::matcher::{self, EntryToMatch, MatchStatus};

/// Trigger that caused this run — recorded on the refresh-log row so
/// the History tab can color-code rows.
#[derive(Debug, Clone, Copy)]
pub enum RefreshTrigger {
    Manual,
    Scheduled,
    PostScan,
}

impl RefreshTrigger {
    fn as_str(self) -> &'static str {
        match self {
            RefreshTrigger::Manual => "manual",
            RefreshTrigger::Scheduled => "scheduled",
            RefreshTrigger::PostScan => "post_scan",
        }
    }
}

/// Outcome the API returns to the caller after an import / refresh run.
#[derive(Debug, Clone, Default, Serialize, Deserialize, utoipa::ToSchema)]
pub struct ImportSummary {
    pub list_id: Uuid,
    pub upstream_changed: bool,
    pub matched: i32,
    pub ambiguous: i32,
    pub missing: i32,
    pub manual: i32,
    pub added: i32,
    pub removed: i32,
    pub reordered: i32,
    pub rematched: i32,
    /// Linked lists (events) whose anchor issue this run removed from the
    /// list. Their links are kept, marked `lost` (linked reading lists).
    #[serde(default)]
    pub links_lost: i32,
    /// Lost links whose anchor issue this run brought back.
    #[serde(default)]
    pub links_restored: i32,
}

/// Apply a freshly-fetched / freshly-parsed CBL to an existing
/// `cbl_lists` row. Replaces entries to mirror the new state, carries
/// each `match_status='manual'` override over to the entry that continues
/// it (the pairing is [`structural_diff`]'s), runs the matcher, and writes
/// a `cbl_refresh_log` row with the structural diff.
pub async fn apply_parsed(
    db: &impl ConnectionTrait,
    list_id: Uuid,
    parsed: &ParsedCbl,
    raw_xml: &str,
    blob_sha: Option<&str>,
    trigger: RefreshTrigger,
) -> Result<ImportSummary, sea_orm::DbErr> {
    let now = Utc::now().fixed_offset();

    // Snapshot existing entries so the diff has a "before" frame.
    let existing: Vec<cbl_entry::Model> = cbl_entry::Entity::find()
        .filter(cbl_entry::Column::CblListId.eq(list_id))
        .order_by_asc(cbl_entry::Column::Position)
        .all(db)
        .await?;

    // The composite key (series, number, volume, year) survives reorders.
    // `structural_diff` pairs each new entry with the stored entry it
    // continues, which is what carries manual overrides and the previous
    // match across the wholesale replace below.
    let prev_keys_in_order: Vec<EntryKey> = existing.iter().map(key_of_entry).collect();
    let new_keys_in_order: Vec<EntryKey> = parsed.books.iter().map(key_of_book).collect();

    // Which occurrence each link / break sits on when its issue is listed
    // more than once, read before the rewrite (positions don't compare
    // across it).
    let before: Vec<super::links::EntryRef> = existing
        .iter()
        .map(|e| super::links::EntryRef {
            position: e.position,
            series_name: e.series_name.clone(),
            issue_number: e.issue_number.clone(),
            volume: e.volume.clone(),
            year: e.year.clone(),
            cv_issue_id: e.cv_issue_id,
        })
        .collect();
    let occurrences = super::links::anchor_occurrences(db, list_id, &before).await?;

    // Replace entries wholesale. Cheaper than per-row UPSERT-by-key, and
    // the cascade FK from cbl_entries → cbl_lists handles cleanup
    // implicitly when we delete the list, but here we're keeping the
    // list row intact.
    cbl_entry::Entity::delete_many()
        .filter(cbl_entry::Column::CblListId.eq(list_id))
        .exec(db)
        .await?;
    #[cfg(debug_assertions)]
    if fail_after_delete_hit(list_id) {
        return Err(sea_orm::DbErr::Custom(
            "injected failure after the entry delete".into(),
        ));
    }

    // Run the matcher fresh on every refresh — even unchanged entries
    // can newly resolve when the scanner adds matching issues.
    let to_match: Vec<EntryToMatch> = parsed
        .books
        .iter()
        .map(|b| EntryToMatch {
            series_name: b.series.clone(),
            number: b.number.clone(),
            volume: b.volume.clone(),
            cv_issue_id: b.comicvine_issue_id(),
            metron_issue_id: b.metron_issue_id(),
        })
        .collect();
    let outcomes = matcher::match_entries(db, &to_match).await?;

    let mut summary = ImportSummary {
        list_id,
        upstream_changed: blob_sha
            .is_some_and(|sha| existing.iter().all(|_| true) && !sha.is_empty()),
        ..Default::default()
    };

    let diff = structural_diff(&prev_keys_in_order, &new_keys_in_order);
    let mut added_diffs = Vec::with_capacity(diff.added.len());
    let mut removed_diffs = Vec::with_capacity(diff.removed.len());
    let mut reordered_diffs = Vec::with_capacity(diff.reordered.len());
    for &i in &diff.added {
        summary.added += 1;
        added_diffs.push(diff_row(i as i32, &parsed.books[i]));
    }
    for &(i, prev_pos) in &diff.reordered {
        let book = &parsed.books[i];
        summary.reordered += 1;
        reordered_diffs.push(serde_json::json!({
            "position": i,
            "previous_position": prev_pos,
            "series": book.series,
            "number": book.number,
        }));
    }

    // Manual matches on stored copies the new file no longer has. A
    // remaining copy of the same key with no manual match of its own takes
    // one over below, so a match made by hand lasts while its book is
    // still in the list.
    let mut dropped_manual: HashMap<&EntryKey, VecDeque<&cbl_entry::Model>> = HashMap::new();
    for &i in &diff.removed {
        let prev = &existing[i];
        summary.removed += 1;
        removed_diffs.push(serde_json::json!({
            "position": i,
            "series": prev.series_name,
            "number": prev.issue_number,
        }));
        if prev.match_status == "manual" {
            dropped_manual
                .entry(&prev_keys_in_order[i])
                .or_default()
                .push_back(prev);
        }
    }

    // Bulk insert the refreshed entries with their match outcomes.
    let mut inserts = Vec::with_capacity(parsed.books.len());
    for (i, (book, outcome)) in parsed.books.iter().zip(outcomes.iter()).enumerate() {
        // The stored entry this one continues, if any.
        let stored = diff.stored_pos[i].map(|p| &existing[p]);
        let manual_entry = stored.filter(|p| p.match_status == "manual").or_else(|| {
            dropped_manual
                .get_mut(&new_keys_in_order[i])
                .and_then(VecDeque::pop_front)
        });

        let (
            status,
            method,
            confidence,
            candidates_json,
            matched_issue_id,
            matched_at,
            user_resolved_at,
        ) = if let Some(prev) = manual_entry {
            // Preserve manual overrides verbatim.
            (
                "manual".to_string(),
                Some("manual".to_string()),
                Some(1.0_f32),
                None::<sea_orm::JsonValue>,
                prev.matched_issue_id.clone(),
                prev.matched_at,
                prev.user_resolved_at,
            )
        } else {
            let prev_match = stored
                .filter(|p| p.match_status == "matched")
                .and_then(|p| p.matched_issue_id.clone());
            let now_match = outcome.issue_id.clone();
            if prev_match.is_some() && now_match.is_none() {
                // Used to match — now missing/ambiguous. The
                // `rematched_count` counter only increments for the
                // opposite transition (was missing → now matched),
                // so we don't bump it here.
            }
            if prev_match.is_none() && now_match.is_some() {
                summary.rematched += 1;
            }
            let candidates = outcome
                .ambiguous_candidates
                .as_ref()
                .map(|cs| serde_json::to_value(cs).unwrap_or(serde_json::json!([])));
            (
                outcome.status.as_str().to_string(),
                outcome.method.map(str::to_owned),
                outcome.confidence,
                candidates,
                outcome.issue_id.clone(),
                if matches!(outcome.status, MatchStatus::Matched) {
                    Some(now)
                } else {
                    None
                },
                None,
            )
        };

        match status.as_str() {
            "matched" => summary.matched += 1,
            "ambiguous" => summary.ambiguous += 1,
            "missing" => summary.missing += 1,
            "manual" => summary.manual += 1,
            _ => {}
        }

        inserts.push(cbl_entry::ActiveModel {
            id: Set(Uuid::now_v7()),
            cbl_list_id: Set(list_id),
            position: Set(i as i32),
            series_name: Set(book.series.clone()),
            issue_number: Set(book.number.clone()),
            volume: Set(book.volume.clone()),
            year: Set(book.year.clone()),
            cv_series_id: Set(book.comicvine_series_id()),
            cv_issue_id: Set(book.comicvine_issue_id()),
            metron_series_id: Set(book.metron_series_id()),
            metron_issue_id: Set(book.metron_issue_id()),
            matched_issue_id: Set(matched_issue_id),
            match_status: Set(status),
            match_method: Set(method),
            match_confidence: Set(confidence),
            ambiguous_candidates: Set(candidates_json),
            matched_at: Set(matched_at),
            user_resolved_at: Set(user_resolved_at),
        });
    }
    if !inserts.is_empty() {
        // Insert in batches to keep statements bounded.
        for chunk in inserts.chunks(500) {
            cbl_entry::Entity::insert_many(chunk.to_vec())
                .exec(db)
                .await?;
        }
    }

    // Linked lists follow their anchor issue to its new position, or are
    // marked lost when it left; same transaction as the entry rewrite.
    let links = super::links::reresolve_parent(db, list_id, &occurrences).await?;
    summary.links_lost = links.lost;
    summary.links_restored = links.restored;

    // Record the structural diff.
    let prev_blob_sha = match cbl_list::Entity::find_by_id(list_id).one(db).await? {
        Some(m) => m.github_blob_sha.clone(),
        None => None,
    };
    let upstream_changed = match (prev_blob_sha.as_deref(), blob_sha) {
        (Some(prev), Some(new)) => prev != new,
        (None, Some(_)) => true,
        // Re-import without a blob SHA (upload / URL without ETag): if
        // the bytes' SHA-256 changed we treat that as upstream-changed,
        // computed by the caller and signaled via the prev-existing
        // count diff. Conservative default: assume changed when any
        // structural diff exists.
        _ => summary.added > 0 || summary.removed > 0 || summary.reordered > 0,
    };
    summary.upstream_changed = upstream_changed;
    let diff_summary = serde_json::json!({
        "added": added_diffs,
        "removed": removed_diffs,
        "reordered": reordered_diffs,
        "links_lost": links.lost,
        "links_restored": links.restored,
    });
    cbl_refresh_log::ActiveModel {
        id: Set(Uuid::now_v7()),
        cbl_list_id: Set(list_id),
        ran_at: Set(now),
        trigger: Set(trigger.as_str().to_owned()),
        upstream_changed: Set(upstream_changed),
        prev_blob_sha: Set(prev_blob_sha),
        new_blob_sha: Set(blob_sha.map(str::to_owned)),
        added_count: Set(summary.added),
        removed_count: Set(summary.removed),
        reordered_count: Set(summary.reordered),
        rematched_count: Set(summary.rematched),
        diff_summary: Set(Some(diff_summary)),
    }
    .insert(db)
    .await?;

    // Bump the list's last-refresh / last-match / blob fields.
    if let Some(list) = cbl_list::Entity::find_by_id(list_id).one(db).await? {
        let mut am: cbl_list::ActiveModel = list.into();
        am.raw_xml = Set(raw_xml.to_owned());
        am.raw_sha256 = Set(sha256_of(raw_xml.as_bytes()));
        am.parsed_name = Set(parsed.name.clone());
        am.parsed_matchers_present = Set(parsed.matchers_present);
        am.num_issues_declared = Set(parsed.num_issues_declared);
        if let Some(sha) = blob_sha {
            am.github_blob_sha = Set(Some(sha.to_owned()));
        }
        am.last_refreshed_at = Set(Some(now));
        am.last_match_run_at = Set(Some(now));
        am.updated_at = Set(now);
        am.update(db).await?;
    }

    Ok(summary)
}

// ───── debug-build fault hook ─────
//
// Lets an integration test fail `apply_parsed` right after the entry
// delete, to prove the caller's transaction leaves the stored list
// unchanged. Keyed by list id so concurrent tests don't interfere. Not
// compiled into release builds.

#[cfg(debug_assertions)]
static FAIL_AFTER_DELETE: std::sync::LazyLock<std::sync::Mutex<std::collections::HashSet<Uuid>>> =
    std::sync::LazyLock::new(Default::default);

/// Make the next [`apply_parsed`] for `list_id` fail after deleting the
/// entries. Debug builds only; for integration tests.
#[cfg(debug_assertions)]
pub fn fail_after_delete_for_tests(list_id: Uuid) {
    FAIL_AFTER_DELETE
        .lock()
        .expect("fault hook lock")
        .insert(list_id);
}

#[cfg(debug_assertions)]
fn fail_after_delete_hit(list_id: Uuid) -> bool {
    FAIL_AFTER_DELETE
        .lock()
        .expect("fault hook lock")
        .remove(&list_id)
}

/// Run the matcher against the existing `cbl_entries` rows without
/// re-importing the file. Used by the post-scan rematch hook so newly-
/// indexed issues lift previously-missing entries into `matched`.
/// Returns the count of entries that transitioned `missing|ambiguous →
/// matched` so the History tab can show a meaningful counter.
pub async fn rematch_existing(
    db: &sea_orm::DatabaseConnection,
    list_id: Uuid,
    trigger: RefreshTrigger,
) -> Result<i32, sea_orm::DbErr> {
    let now = Utc::now().fixed_offset();
    let entries: Vec<cbl_entry::Model> = cbl_entry::Entity::find()
        .filter(cbl_entry::Column::CblListId.eq(list_id))
        .order_by_asc(cbl_entry::Column::Position)
        .all(db)
        .await?;
    if entries.is_empty() {
        return Ok(0);
    }
    let to_match: Vec<EntryToMatch> = entries
        .iter()
        .map(|e| EntryToMatch {
            series_name: e.series_name.clone(),
            number: e.issue_number.clone(),
            volume: e.volume.clone(),
            cv_issue_id: e.cv_issue_id,
            metron_issue_id: e.metron_issue_id,
        })
        .collect();
    let outcomes = matcher::match_entries(db, &to_match).await?;
    let txn = db.begin().await?;
    let mut rematched = 0;
    for (entry, outcome) in entries.iter().zip(outcomes.iter()) {
        if entry.match_status == "manual" {
            continue;
        }
        let was_unmatched = entry.match_status != "matched";
        let now_matched = matches!(outcome.status, MatchStatus::Matched);
        let mut am: cbl_entry::ActiveModel = entry.clone().into();
        am.match_status = Set(outcome.status.as_str().to_owned());
        am.match_method = Set(outcome.method.map(str::to_owned));
        am.match_confidence = Set(outcome.confidence);
        am.matched_issue_id = Set(outcome.issue_id.clone());
        am.ambiguous_candidates = Set(outcome
            .ambiguous_candidates
            .as_ref()
            .map(|cs| serde_json::to_value(cs).unwrap_or(serde_json::json!([]))));
        if now_matched {
            am.matched_at = Set(Some(now));
            if was_unmatched {
                rematched += 1;
            }
        }
        am.update(&txn).await?;
    }
    if let Some(list) = cbl_list::Entity::find_by_id(list_id).one(&txn).await? {
        let mut am: cbl_list::ActiveModel = list.into();
        am.last_match_run_at = Set(Some(now));
        am.update(&txn).await?;
    }
    if rematched > 0 {
        cbl_refresh_log::ActiveModel {
            id: Set(Uuid::now_v7()),
            cbl_list_id: Set(list_id),
            ran_at: Set(now),
            trigger: Set(trigger.as_str().to_owned()),
            upstream_changed: Set(false),
            prev_blob_sha: Set(None),
            new_blob_sha: Set(None),
            added_count: Set(0),
            removed_count: Set(0),
            reordered_count: Set(0),
            rematched_count: Set(rematched),
            diff_summary: Set(None),
        }
        .insert(&txn)
        .await?;
    }
    txn.commit().await?;
    Ok(rematched)
}

#[derive(Debug, Clone, Eq, Hash, PartialEq)]
struct EntryKey {
    series: String,
    number: String,
    volume: Option<String>,
    year: Option<String>,
}

/// How the fetched entry keys (`new`) line up with the stored ones
/// (`prev`).
///
/// Entries pair by key and by occurrence: the k-th copy of a key in the
/// new list continues the k-th stored copy of that key. A key that appears
/// once on each side pairs with itself, and a repeated key pairs copy for
/// copy, so two identical sequences have no differences. When the sides
/// hold a different number of copies of a key, the copies are
/// interchangeable, so the surplus is counted from the end: extra new
/// copies are `added`, extra stored copies are `removed`.
#[derive(Debug, Default, PartialEq, Eq)]
struct StructuralDiff {
    /// For each new position, the stored position of the entry it
    /// continues; `None` for an entry that is new to the list.
    stored_pos: Vec<Option<usize>>,
    /// New positions that continue no stored entry, ascending.
    added: Vec<usize>,
    /// `(new position, previous position)` of each continued entry that
    /// now sits at another position, ascending by new position. Positions
    /// are absolute: an insertion moves, and so counts, every entry after
    /// it.
    reordered: Vec<(usize, usize)>,
    /// Stored positions that no new entry continues, ascending.
    removed: Vec<usize>,
}

/// O(n): one queue of stored positions per key, drained front to back as
/// the new list is walked.
fn structural_diff(prev: &[EntryKey], new: &[EntryKey]) -> StructuralDiff {
    let mut stored_copies: HashMap<&EntryKey, VecDeque<usize>> = HashMap::with_capacity(prev.len());
    for (i, key) in prev.iter().enumerate() {
        stored_copies.entry(key).or_default().push_back(i);
    }
    let mut continued = vec![false; prev.len()];
    let mut diff = StructuralDiff {
        stored_pos: Vec::with_capacity(new.len()),
        ..Default::default()
    };
    for (i, key) in new.iter().enumerate() {
        let stored = stored_copies.get_mut(key).and_then(VecDeque::pop_front);
        match stored {
            None => diff.added.push(i),
            Some(prev_pos) => {
                continued[prev_pos] = true;
                if prev_pos != i {
                    diff.reordered.push((i, prev_pos));
                }
            }
        }
        diff.stored_pos.push(stored);
    }
    diff.removed = (0..prev.len()).filter(|&i| !continued[i]).collect();
    diff
}

fn key_of_book(b: &parsers::cbl::ParsedCblBook) -> EntryKey {
    EntryKey {
        series: b.series.clone(),
        number: b.number.clone(),
        volume: b.volume.clone(),
        year: b.year.clone(),
    }
}

fn key_of_entry(e: &cbl_entry::Model) -> EntryKey {
    EntryKey {
        series: e.series_name.clone(),
        number: e.issue_number.clone(),
        volume: e.volume.clone(),
        year: e.year.clone(),
    }
}

fn diff_row(position: i32, b: &parsers::cbl::ParsedCblBook) -> serde_json::Value {
    serde_json::json!({
        "position": position,
        "series": b.series,
        "number": b.number,
        "volume": b.volume,
    })
}

pub fn sha256_of(bytes: &[u8]) -> Vec<u8> {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hasher.finalize().to_vec()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(series: &str, number: &str) -> EntryKey {
        EntryKey {
            series: series.to_owned(),
            number: number.to_owned(),
            volume: None,
            year: None,
        }
    }

    /// `count` distinct keys.
    fn distinct(count: usize) -> Vec<EntryKey> {
        (0..count).map(|i| k("S", &i.to_string())).collect()
    }

    /// A deterministic pseudo-random sequence (xorshift).
    fn rng() -> impl FnMut() -> u64 {
        let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
        move || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        }
    }

    /// The pairing rule written the slow way: each new entry continues the
    /// earliest stored entry with its key that no earlier new entry took.
    fn paired_reference(prev: &[EntryKey], new: &[EntryKey]) -> StructuralDiff {
        let mut taken = vec![false; prev.len()];
        let mut diff = StructuralDiff::default();
        for (i, key) in new.iter().enumerate() {
            let stored = (0..prev.len()).find(|&p| !taken[p] && &prev[p] == key);
            match stored {
                None => diff.added.push(i),
                Some(p) => {
                    taken[p] = true;
                    if p != i {
                        diff.reordered.push((i, p));
                    }
                }
            }
            diff.stored_pos.push(stored);
        }
        diff.removed = (0..prev.len()).filter(|&p| !taken[p]).collect();
        diff
    }

    /// `(added, reordered, removed)` under the rule this diff had before
    /// copies were paired, kept verbatim: every new entry is compared with
    /// the first stored position of its key. The two rules agree whenever
    /// no key repeats, and only then.
    fn first_copy_reference(
        prev: &[EntryKey],
        new: &[EntryKey],
    ) -> (Vec<usize>, Vec<(usize, usize)>, Vec<usize>) {
        let prev_keyset: std::collections::HashSet<EntryKey> = prev.iter().cloned().collect();
        let new_keyset: std::collections::HashSet<EntryKey> = new.iter().cloned().collect();
        let (mut added, mut reordered, mut removed) = (Vec::new(), Vec::new(), Vec::new());
        for (i, key) in new.iter().enumerate() {
            if !prev_keyset.contains(key) {
                added.push(i);
            } else if let Some(prev_pos) = prev.iter().position(|p| p == key)
                && prev_pos != i
            {
                reordered.push((i, prev_pos));
            }
        }
        for (i, prev_key) in prev.iter().enumerate() {
            if !new_keyset.contains(prev_key) {
                removed.push(i);
            }
        }
        (added, reordered, removed)
    }

    #[test]
    fn structural_diff_matches_the_slow_pairing_with_repeats_and_reorders() {
        let [a, b, c, d, e]: [EntryKey; 5] = distinct(5).try_into().unwrap();
        let cases: Vec<(Vec<EntryKey>, Vec<EntryKey>)> = vec![
            (vec![], vec![a.clone(), b.clone()]),
            (vec![a.clone(), b.clone()], vec![]),
            (
                vec![a.clone(), b.clone(), c.clone()],
                vec![a.clone(), b.clone(), c.clone()],
            ),
            (
                vec![a.clone(), b.clone(), c.clone()],
                vec![c.clone(), a.clone(), b.clone()],
            ),
            // Repeats in the stored list, the new list, and both.
            (
                vec![a.clone(), a.clone(), b.clone()],
                vec![b.clone(), a.clone(), a.clone()],
            ),
            (
                vec![a.clone(), b.clone()],
                vec![a.clone(), b.clone(), a.clone(), d.clone(), d.clone()],
            ),
            (
                vec![c.clone(), a.clone(), c.clone(), b.clone(), c.clone()],
                vec![b.clone(), c.clone(), e.clone(), c.clone(), a.clone()],
            ),
            (
                vec![a.clone(), b.clone(), b.clone(), d.clone()],
                vec![d.clone(), e.clone(), b.clone()],
            ),
        ];
        for (prev, new) in &cases {
            assert_eq!(
                structural_diff(prev, new),
                paired_reference(prev, new),
                "prev={prev:?} new={new:?}"
            );
        }

        // Larger pseudo-random lists with many repeats.
        let pool = [a, b, c, d, e];
        let mut next = rng();
        for _ in 0..200 {
            let prev: Vec<EntryKey> = (0..(next() % 40))
                .map(|_| pool[(next() % 5) as usize].clone())
                .collect();
            let new: Vec<EntryKey> = (0..(next() % 40))
                .map(|_| pool[(next() % 5) as usize].clone())
                .collect();
            assert_eq!(
                structural_diff(&prev, &new),
                paired_reference(&prev, &new),
                "prev={prev:?} new={new:?}"
            );
        }
    }

    #[test]
    fn lists_without_repeats_diff_as_they_did_under_the_first_copy_rule() {
        let [a, b, c, d]: [EntryKey; 4] = distinct(4).try_into().unwrap();
        // One entry inserted at the top: it is added, and every entry after
        // it sits one position lower.
        let diff = structural_diff(
            &[a.clone(), b.clone(), c.clone()],
            &[d.clone(), a.clone(), b.clone(), c.clone()],
        );
        assert_eq!(diff.added, vec![0]);
        assert_eq!(diff.reordered, vec![(1, 0), (2, 1), (3, 2)]);
        assert_eq!(diff.removed, Vec::<usize>::new());
        // One entry replaced in place.
        let diff = structural_diff(&[a.clone(), b, c.clone()], &[a, d, c]);
        assert_eq!(diff.added, vec![1]);
        assert_eq!(diff.reordered, Vec::<(usize, usize)>::new());
        assert_eq!(diff.removed, vec![1]);

        // Random orderings of random subsets of twelve distinct keys.
        let pool = distinct(12);
        let mut next = rng();
        let mut subset = || {
            let mut keys = pool.clone();
            for i in (1..keys.len()).rev() {
                keys.swap(i, (next() % (i as u64 + 1)) as usize);
            }
            keys.truncate((next() % (pool.len() as u64 + 1)) as usize);
            keys
        };
        for _ in 0..300 {
            let (prev, new) = (subset(), subset());
            let diff = structural_diff(&prev, &new);
            assert_eq!(
                (diff.added, diff.reordered, diff.removed),
                first_copy_reference(&prev, &new),
                "prev={prev:?} new={new:?}"
            );
        }
    }

    #[test]
    fn identical_lists_with_a_repeated_key_have_no_diff() {
        let a = k("A", "1");
        let b = k("B", "1");
        let list = vec![a.clone(), b.clone(), a.clone(), a.clone(), b];
        let diff = structural_diff(&list, &list);
        assert_eq!(diff.added, Vec::<usize>::new());
        assert_eq!(diff.removed, Vec::<usize>::new());
        assert_eq!(diff.reordered, Vec::<(usize, usize)>::new());
        // Every copy continues the stored copy at its own position.
        assert_eq!(diff.stored_pos, (0..5).map(Some).collect::<Vec<_>>());

        // A list that is one key throughout, at the import cap.
        let list = vec![a; 5_000];
        let diff = structural_diff(&list, &list);
        assert!(diff.added.is_empty() && diff.removed.is_empty() && diff.reordered.is_empty());
    }

    #[test]
    fn an_extra_copy_of_a_repeated_key_is_added() {
        let a = k("A", "1");
        let b = k("B", "1");
        // Appended: only the new copy differs.
        let diff = structural_diff(
            &[a.clone(), b.clone(), a.clone()],
            &[a.clone(), b.clone(), a.clone(), a.clone()],
        );
        assert_eq!(diff.added, vec![3]);
        assert_eq!(diff.reordered, Vec::<(usize, usize)>::new());
        assert_eq!(diff.removed, Vec::<usize>::new());
        assert_eq!(diff.stored_pos, vec![Some(0), Some(1), Some(2), None]);

        // A key stored once and now listed twice: the first copy continues
        // the stored one, the second is the added one, and B moved down.
        let diff = structural_diff(&[a.clone(), b.clone()], &[a.clone(), a, b]);
        assert_eq!(diff.added, vec![1]);
        assert_eq!(diff.reordered, vec![(2, 1)]);
        assert_eq!(diff.removed, Vec::<usize>::new());
    }

    #[test]
    fn a_dropped_copy_of_a_repeated_key_is_removed() {
        let a = k("A", "1");
        let b = k("B", "1");
        let c = k("C", "2");
        // The second A is gone; C moved up.
        let diff = structural_diff(
            &[a.clone(), b.clone(), a.clone(), c.clone()],
            &[a.clone(), b.clone(), c],
        );
        assert_eq!(diff.added, Vec::<usize>::new());
        assert_eq!(diff.reordered, vec![(2, 3)]);
        assert_eq!(diff.removed, vec![2]);

        // Copies are interchangeable, so the last stored copy is the one
        // reported as removed, whichever the source dropped.
        let diff = structural_diff(&[a.clone(), a.clone(), b.clone()], &[a.clone(), b.clone()]);
        assert_eq!(diff.reordered, vec![(1, 2)]);
        assert_eq!(diff.removed, vec![1]);

        // Every copy gone.
        let diff = structural_diff(&[a.clone(), b.clone(), a], &[b]);
        assert_eq!(diff.added, Vec::<usize>::new());
        assert_eq!(diff.reordered, vec![(0, 1)]);
        assert_eq!(diff.removed, vec![0, 2]);
    }

    #[test]
    fn a_moved_copy_of_a_repeated_key_is_reordered() {
        let a = k("A", "1");
        let b = k("B", "1");
        let c = k("C", "2");
        // The second A moved to the end; B and C moved up.
        let diff = structural_diff(
            &[a.clone(), a.clone(), b.clone(), c.clone()],
            &[a.clone(), b.clone(), c, a.clone()],
        );
        assert_eq!(diff.added, Vec::<usize>::new());
        assert_eq!(diff.removed, Vec::<usize>::new());
        assert_eq!(diff.reordered, vec![(1, 2), (2, 3), (3, 1)]);

        // New #0 (the first A) was stored at 1 and new #1 (B) at 0. New #2
        // (the second A) continues the second stored A, still at 2, so it
        // has not moved; under the first-copy rule it read as moved from 1.
        let diff = structural_diff(&[b.clone(), a.clone(), a.clone()], &[a.clone(), b, a]);
        assert_eq!(diff.added, Vec::<usize>::new());
        assert_eq!(diff.removed, Vec::<usize>::new());
        assert_eq!(diff.reordered, vec![(0, 1), (1, 0)]);
    }
}
