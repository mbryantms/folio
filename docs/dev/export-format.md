# User-data export format

`GET /api/me/export` returns one JSON document with everything the
calling user owns. It is the app-level dump that a `pg_dump` is not: a
Postgres backup restores the whole server, but it cannot survive a
library re-import that changes issue ids, and it cannot be handed to
another Folio instance. The export can.

There is **no import endpoint** (owner decision, roadmap 2.2). The
document is a durable, self-describing copy of the user's data and the
base shape for the notes export (roadmap 5.1). Restoring a server is
still `pg_restore` per [`docs/install/backup.md`](../install/backup.md).

- Handler: [`crates/server/src/api/account_export.rs`](../../crates/server/src/api/account_export.rs)
- Tests: [`crates/server/tests/user_export.rs`](../../crates/server/tests/user_export.rs)
  (section counts, identity keys, per-user isolation) and the query-count
  bound in [`perf_regressions.rs`](../../crates/server/tests/perf_regressions.rs)
- UI: "Export my data" on `/settings/account`
  ([`DataExportCard`](../../web/components/settings/DataExportCard.tsx))
- Auth: cookie or Bearer; only the caller's rows. Rate-limited at
  6 / min / IP (`rate_limit::USER_EXPORT`).
- Response headers: `Content-Type: application/json`,
  `Content-Disposition: attachment; filename="folio-export-YYYY-MM-DD.json"`.

## Envelope

```json
{
  "format": "folio-user-export",
  "version": 2,
  "exported_at": "2026-09-29T10:15:00+00:00",
  "user": { "id": "<uuid>", "email": "a@example.com", "display_name": "A" },
  "sections": { ... }
}
```

| Field | Notes |
|---|---|
| `format` | Always `folio-user-export`. |
| `version` | Integer. Bumped on any breaking change to the envelope or a section (see the changelog at the end). Additive fields do not bump it. |
| `exported_at` | RFC 3339. |
| `user` | The exporting account. `email` is `null` for OIDC users without an email claim. |
| `sections` | One key per section below. Every list section is present even when empty (`[]`); `want_to_read` is `null` when never seeded; `preferences` is always an object. |

All timestamps are RFC 3339 strings. All ids are Folio's internal ids
(`uuid` for most tables, BLAKE3 hex for issues) and are included for
traceability, never as the only key.

## Identity keys

Every reference to an issue or a series carries enough to re-resolve it
on a rebuilt library, where `issues.id` may differ.

**`IssueRef`**

| Field | Type | Notes |
|---|---|---|
| `issue_id` | string | `issues.id` (BLAKE3 hex). |
| `content_hash` | string \| null | `issues.content_hash` — the primary portable key. |
| `series_id` | uuid \| null | `issues.series_id`. |
| `series_name` | string \| null | `series.name`. |
| `series_year` | int \| null | `series.year` (null when untagged). |
| `issue_number` | string \| null | `issues.number_raw`, exactly as tagged. |
| `library_slug` | string \| null | `libraries.slug`. |

**`SeriesRef`**

| Field | Type | Notes |
|---|---|---|
| `series_id` | uuid | `series.id`. |
| `series_name` | string \| null | `series.name`. |
| `series_year` | int \| null | `series.year`. |
| `library_slug` | string \| null | `libraries.slug`. |

Hydrated fields are `null` when the referenced row no longer exists
(the row would normally have been cascade-deleted with it), and the
naming fields (`series_name`, `series_year`, `issue_number`,
`library_slug`) are `null` for an issue or series the user can no longer
see (outside their library grant or above their age cap): the row is
still the user's data and keeps its ids and `content_hash` for a
re-import, but the document names nothing hidden. Soft-removed issues
and series still hydrate in full: the export never drops a user row
because its target is pending removal.

Fallback resolution order for a consumer: `content_hash` →
`(series_name, series_year, issue_number)` → `issue_id`.

## Sections

### `progress` — `progress_records`

One row per issue the user has opened or marked.

| Field | Type |
|---|---|
| `issue` | `IssueRef` |
| `run` | int — reading-run counter; 0 is the first read, each explicit re-read opens the next run (see [`reading-progress.md`](reading-progress.md)) |
| `last_page` | int (0-based) within the current run |
| `percent` | float 0..1 |
| `finished` | bool |
| `finished_at` | timestamp \| null |
| `is_backfill` | bool — set by bulk/sync writes, not active reading |
| `device` | string \| null |
| `page_hash` | string \| null — hex BLAKE3 of the page image at `last_page` ([`reading-progress.md`](reading-progress.md#page-anchoring-when-the-archive-changes)); null until the page could be hashed |
| `updated_at` | timestamp |

### `markers` — `markers`

Bookmarks, notes, favorites and highlights. Every column is exported.

| Field | Type |
|---|---|
| `id` | uuid |
| `issue` | `IssueRef` |
| `page_index` | int (0-based) |
| `kind` | `bookmark` \| `note` \| `favorite` \| `highlight` |
| `is_favorite` | bool (legacy per-marker star) |
| `tags` | string[] |
| `region` | object \| null — `{x, y, w, h, shape}` in 0–100 % of the page |
| `selection` | object \| null — `{text?, image_hash?, ocr_confidence?}` |
| `body` | string \| null — Markdown; required for notes |
| `color` | string \| null — palette token |
| `hidden_from_log` | bool |
| `page_hash` | string \| null — hex BLAKE3 of the page image at `page_index`; null until the page could be hashed |
| `created_at`, `updated_at` | timestamp |

### `collections` — `saved_views` (`kind = collection`) + `collection_entries`

User-authored collections. The system Want to Read collection is split
out into `want_to_read` and is **not** repeated here.

| Field | Type |
|---|---|
| `id` | uuid |
| `name` | string |
| `description` | string \| null |
| `system_key` | always `null` in this section |
| `custom_tags` | string[] |
| `preserve_canonical_order` | bool (OPDS feed ordering) |
| `created_at`, `updated_at` | timestamp |
| `entries` | `CollectionEntry[]` in `position` order |

`CollectionEntry`:

| Field | Type |
|---|---|
| `position` | int (0-based) |
| `entry_kind` | `issue` \| `series` \| `list` |
| `issue` | `IssueRef` \| null — set when `entry_kind = issue` |
| `series` | `SeriesRef` \| null — set when `entry_kind = series` |
| `list` | `ListRef` \| null — set when `entry_kind = list` (a reading list kept in the collection) |
| `added_at` | timestamp |

### `want_to_read` — the per-user system collection

Same shape as one `collections` element, with `system_key = "want_to_read"`.
`null` when the user has never visited a surface that seeds it.

### `saved_views` — `saved_views` (`kind != collection`)

Filter views and CBL-backed views the user owns.

| Field | Type |
|---|---|
| `id` | uuid |
| `kind` | `filter_series` \| `cbl` |
| `name` | string |
| `description` | string \| null |
| `custom_year_start`, `custom_year_end` | int \| null |
| `custom_tags` | string[] |
| `match_mode` | `all` \| `any` \| null |
| `conditions` | array \| null — the filter DSL, `[{group_id, field, op, value}]` |
| `sort_field`, `sort_order` | string \| null |
| `result_limit` | int \| null |
| `cbl_list_id` | uuid \| null — for `kind = cbl` |
| `created_at`, `updated_at` | timestamp |

CBL lists themselves are not embedded; they have their own XML export
(`GET /api/me/cbl-lists/{id}/export`) and are re-importable from file
or URL.

### `ratings` — `user_ratings`

| Field | Type |
|---|---|
| `target_type` | `issue` \| `series` |
| `issue` | `IssueRef` \| null — set when `target_type = issue` |
| `series` | `SeriesRef` \| null — set when `target_type = series` |
| `rating` | float, 0..5 in half steps |
| `created_at`, `updated_at` | timestamp |

### `custom_pages` — `user_page` + `user_view_pins`

Every page including the system Home page (`is_system = true`), each
with its pinned rails.

| Field | Type |
|---|---|
| `id` | uuid |
| `name`, `slug` | string |
| `is_system` | bool |
| `position` | int |
| `description` | string \| null |
| `created_at`, `updated_at` | timestamp |
| `pins` | `ViewPin[]` in `position` order |

`ViewPin`:

| Field | Type |
|---|---|
| `view_id` | uuid |
| `view_kind` | `filter_series` \| `cbl` \| `system` \| `collection` \| null |
| `view_name` | string \| null |
| `view_system_key` | string \| null — e.g. `continue_reading`, `on_deck`, `want_to_read` |
| `position` | int |
| `pinned` | bool — rail visible on the page |
| `show_in_sidebar` | bool |
| `icon` | string \| null — Lucide key override |

Pins may reference system views the user does not own; `view_kind` /
`view_name` / `view_system_key` are hydrated so the pin is recognisable
after a rebuild.

### `sidebar` — `user_sidebar_entries`

Per-entry overrides of the left navigation. Missing entries mean
"default".

| Field | Type |
|---|---|
| `kind` | `builtin` \| `library` \| `view` \| `header` \| `spacer` |
| `ref_id` | string — registry key, library uuid, or view uuid |
| `visible` | bool |
| `position` | int |
| `label` | string \| null |

### `rail_dismissals` — `rail_dismissals`

| Field | Type |
|---|---|
| `target_kind` | `issue` \| `series` \| `cbl` |
| `target_id` | string |
| `dismissed_at` | timestamp |

### `reading_log` — `reading_sessions`

Every session the user owns, including ones hidden from the activity
feed (`hidden_from_log = true`).

| Field | Type |
|---|---|
| `id` | uuid |
| `issue` | `IssueRef` |
| `client_session_id` | string |
| `started_at`, `last_heartbeat_at` | timestamp |
| `ended_at` | timestamp \| null |
| `active_ms` | int |
| `distinct_pages_read`, `page_turns` | int |
| `start_page`, `end_page`, `furthest_page` | int (0-based) |
| `device` | string \| null |
| `view_mode` | `single` \| `double` \| `webtoon` \| null |
| `client_meta` | object |
| `hidden_from_log` | bool |

### `preferences` — columns on `users`

Raw stored values; `null` means "no preference, use the default".

| Field | Type |
|---|---|
| `default_reading_direction` | `ltr` \| `rtl` \| `auto` \| null |
| `default_fit_mode` | `width` \| `height` \| `original` \| null |
| `default_view_mode` | `single` \| `double` \| `webtoon` \| null |
| `reader_page_line` | `off` \| `controls` \| `always` \| null |
| `default_page_animation` | `off` \| `slide` \| `fade` \| null |
| `default_cover_solo` | bool |
| `theme` | `system` \| `dark` \| `light` \| `amber` \| null |
| `accent_color` | string \| null |
| `density` | `comfortable` \| `compact` \| null |
| `keybinds` | object — `{ action_name: key_string }` reader overrides |
| `activity_tracking_enabled` | bool |
| `timezone` | IANA string |
| `reading_min_active_ms`, `reading_min_pages`, `reading_idle_ms` | int |
| `language` | BCP-47 tag |
| `exclude_from_aggregates` | bool |
| `show_marker_count` | bool |
| `opds_wtr_reorder`, `opds_progress_glyphs` | bool |
| `max_rails_per_page` | int |

### `reading_list_links` — `reading_list_links`

Links on the reading lists the user owns (see
[reading-list-links.md](reading-list-links.md)).

| Field | Type |
|---|---|
| `id` | uuid |
| `kind` | `event` \| `continues` |
| `parent`, `child` | `ListRef` |
| `anchor` | `Anchor` \| null — `null` for `continues` |
| `placement` | `manual` \| `auto_twin` \| `auto_chain` |
| `sort_within_anchor` | int |
| `created_at` | timestamp |

### `reading_list_breaks` — `reading_list_breaks`

| Field | Type |
|---|---|
| `id` | uuid |
| `list` | `ListRef` |
| `label` | string \| null |
| `anchor` | `Anchor` |
| `created_at` | timestamp |

### `reading_list_skips` — `reading_list_link_skips`

The events the user chose to skip, in their own lists and in shared ones.

| Field | Type |
|---|---|
| `parent` | `ListRef` — the list the event is read in |
| `child` | `ListRef` — the event |
| `skipped_at` | timestamp |

`ListRef`: `{list_id, name, catalog_path}`. `name` is the CBL `<Name>`
(`null` when the list is gone); `catalog_path` is set for catalog imports.
Both survive a re-import, the id does not.

`Anchor`: `{cv_issue_id, series, number, volume, year, position_hint,
status}`. The issue the link or break sits after, keyed by ComicVine id
when known, else series / number / volume / year; never an entry id.
`status` is `placed` or `lost`.

## What is not included

- Anything not owned by the user: library metadata, issue metadata edits
  (these live on the issue and are covered by sidecar writeback), admin
  settings, other users' data.
- Credentials: password hash, TOTP secret, app passwords, sessions.
- CBL list bodies (see `saved_views` above). Each list's own export
  also takes `?inline_events=true` for a single "with events" file.
- Library-access grants (an admin decision, not user data).

## Query shape

The handler issues one bounded query per section, one hydrate for pinned
views, and three IN-batched identity lookups (issues → series →
libraries, 1000 ids per batch). No per-row lookups; the bound is pinned
by `MAX_QUERIES_USER_EXPORT` in `perf_regressions.rs`. The document is
built in memory — its size is bounded by a single user's activity, not
by the library.

## Notes export

`GET /api/me/markers/export?format=md|json` (roadmap WP-5.1) is the
markers-only twin of this document, for dropping notes into another
app. It reuses the `markers` section's shape above (`ExportMarker` +
`IssueRef`), so a marker is described the same way in both documents.

- Handler: [`crates/server/src/api/markers_export.rs`](../../crates/server/src/api/markers_export.rs)
- Tests: [`crates/server/tests/markers_export.rs`](../../crates/server/tests/markers_export.rs);
  the Markdown layout is pinned by the snapshot
  [`crates/server/tests/snapshots/notes_export.md`](../../crates/server/tests/snapshots/notes_export.md)
  (rewrite with `UPDATE_SNAPSHOTS=1` after an intentional change).
- UI: "Export" menu on `/bookmarks`
  ([`NotesExportMenu`](../../web/components/markers/NotesExportMenu.tsx)).
- Auth: cookie or Bearer; every marker the caller owns, every kind, and
  every issue-level closing note (owner decision 2026-09-30: the export
  is the user's own data). Content that is no longer available is
  exported in one of two ways:
  - **Soft-removed** (the issue, or its series): the entry keeps its
    series and issue identity, carries `available: false` and no
    `jump_url`, and reads `(no longer available)` in Markdown.
  - **No longer visible** (outside the library grant or above the age
    cap): nothing about the content is named. Its markers sit in one
    anonymous group, last, with `series.series_id` the nil UUID,
    `series_name` "No longer available" and no year or library: one
    issue entry holds the markers, grouped by page, each with only the
    fields the user wrote (id, kind, page index, favourite, tags, region,
    selection, body, colour, timestamps), a blank `issue` reference
    (`issue_id` empty, every other field `null`), `available: false` and
    no `jump_url`; each closing note on such an issue is an entry of its
    own with `pages` empty and no rating. In Markdown the group has the
    `## No longer available` heading and no issue headings.
  Rate-limited at 6 / min / IP in its own bucket (`rate_limit::NOTES_EXPORT`).
- `format` defaults to `md`; an unknown value is a 400.
- Response headers: `text/markdown; charset=utf-8` or `application/json`,
  `Content-Disposition: attachment; filename="folio-notes-YYYY-MM-DD.{md,json}"`.

**Grouping and order.** Series by name (case-folded) then year; issues by
`sort_number` (NULLs last); pages ascending; markers on a page oldest
first. Only pages that carry a marker appear.

**Closing notes.** An issue-level closing note (`user_issue_notes`, written
from the reader's end-of-issue Wrap up pane) rides on its issue as
`closing_note: { body, rating, created_at, updated_at }` and counts in
the top-level `closing_notes`. An issue with a note and no markers still
appears, with `pages` empty. In Markdown it renders under the issue
heading, before any page, as `**Closing note** · ★★★★½ (4.5/5)` followed
by the body verbatim. The same notes also list on `/bookmarks` through
`GET /me/bookmarks` (`crates/server/src/api/bookmarks_feed.rs`), the
union feed the page reads instead of `/me/markers`.

**Jump URL.** Every available marker carries `jump_url` =
`{COMIC_PUBLIC_URL}/markers/{id}`, the marker permalink. That bare route
303s to `/read/{series_slug}/{issue_slug}?page=<page_index>&peek=1` for
the owner, 404s for anyone else or when the issue is no longer visible,
and sends a request with no session to `/sign-in?next=/markers/{id}`.
Going through the id rather than slugs keeps pasted links working after
a rename. "Copy link" on a `/bookmarks` card copies the same URL.

**JSON envelope**

```json
{
  "format": "folio-notes-export",
  "version": 1,
  "exported_at": "2026-09-30T10:15:00+00:00",
  "total": 5,
  "series": [
    {
      "series": { "series_id": "…", "series_name": "Saga", "series_year": 2012, "library_slug": "comics" },
      "issues": [
        {
          "issue": { "issue_id": "…", "content_hash": "…", "issue_number": "1", "…": "…" },
          "issue_title": "Chapter One",
          "pages": [
            { "page_index": 2, "markers": [ { "id": "…", "kind": "note", "body": "…", "…": "…", "available": true, "jump_url": "https://folio.example/markers/…" } ] }
          ]
        }
      ]
    }
  ]
}
```

**Markdown layout**: `#` title, an `Exported <ts> · N markers` line,
then `## Series (year)`, `### #number · title`, `#### Page n` (1-based),
and per marker a line `**Kind** [★] · [Jump to page](url) [· tags: `a`, `b`]`
(`(no longer available)` instead of the link for an unavailable marker),
the captured text (`selection.text`) as a blockquote, and the note body
verbatim.

## Holdings CSV

`GET /api/me/holdings.csv?scope=series|issues&library=<slug>` (product
audit 2026-11 §5 item 14) lists what the caller can see as a spreadsheet:
one row per series (`scope=series`, the default) or per issue file
(`scope=issues`), optionally limited to one library.

- Handler: [`crates/server/src/api/holdings_export.rs`](../../crates/server/src/api/holdings_export.rs)
- Tests: [`crates/server/tests/holdings_export.rs`](../../crates/server/tests/holdings_export.rs)
- UI: Settings → Account → Holdings
  ([`HoldingsExportCard`](../../web/components/settings/HoldingsExportCard.tsx)),
  a plain `<a download>` so the browser streams the file to disk.
- Auth: cookie or Bearer. Visibility is the list rule
  (`access::visible_series_select` / `visible_issues_select`): library
  granted, within the age cap, series and issue not soft-deleted, and for
  issues scan state `active`. An unknown or invisible `library` slug is a
  404; an unknown `scope` is a 400. Rate-limited at 6 / min / IP in its
  own bucket (`rate_limit::HOLDINGS_EXPORT`).
- Response: `text/csv; charset=utf-8`, `Cache-Control: private, no-store`,
  `Content-Disposition: attachment; filename="folio-holdings-<scope>-YYYY-MM-DD.csv"`.
  The body streams in id-keyset batches of 500 (`HOLDINGS_BATCH`), so its
  size does not bound server memory. A database error on a later batch
  ends the body early (a truncated download); the first batch is read
  before the headers go out, so an up-front failure is a 500 envelope.

**Encoding.** UTF-8 **with a byte-order mark** (`EF BB BF`) so Excel opens
non-ASCII names correctly; RFC 4180 quoting (a field with a comma, quote,
CR or LF is quoted, quotes doubled) and CRLF record ends. A text cell a
spreadsheet would evaluate as a formula (leading `=`, `+`, `-`, `@`, tab
or CR) gets a leading `'`, except plain numbers such as issue `-1`. Rows
come out in id order; sort in the spreadsheet. Empty cell = unknown.

**Series columns**: `library` (name), `publisher`, `series`, `volume`,
`start_year`, `status`, `issues_owned` (visible active issues),
`total_issues` (the series' known issue count, empty when unknown),
`issues_read` (owned issues the caller finished), `comicvine_id`,
`metron_id`, `gcd_id` (series-level `external_ids`), then `folder_path`
for admins only.

**Issue columns**: `library`, `publisher` (series), `series`, `volume`
(the issue's, else the series'), `number` (as tagged), `title`,
`cover_date` (`YYYY-MM-DD`, `YYYY-MM` or `YYYY` depending on what the
tags carry), `format`, `page_count`, `file_size_bytes`, `read_state`
(`read` / `in_progress` / `unread`, the same rollup as
`GET /issues?read_status=`), `comicvine_id`, `metron_id`, `gcd_id`
(issue-level `external_ids`), then `file_path` for admins only.

## Reading-log CSV

`GET /me/reading-log/export` returns the reading-log feed (same filters as
`GET /me/reading-log`, up to 50,000 most recent events) as
`text/csv; charset=utf-8`, one row per event: `occurred_at`, `kind`,
`series`, `series_year`, `publisher`, `issue_number`, `issue_title`,
`started_at`, `ended_at`, `active_minutes`, `pages_read`,
`total_sessions`, `is_reread`, `total_issues`, `span_days`,
`marker_kind`, `tags`. RFC 4180 quoting. The text columns that carry
archive metadata or user input (`series`, `publisher`, `issue_number`,
`issue_title`, `marker_kind`, `tags`) use the same guard as the holdings
CSV (`util::csv_cell::formula_safe`): a cell starting with `=`, `+`, `-`,
`@`, tab or CR gets a leading `'`, except plain numbers such as issue
`-1`. Timestamps, counts and `kind` are written as the server formats
them.

## Download file names

Every `Content-Disposition` the server sends (these exports, archive
downloads, page bytes, `.cbl` exports) is built by
`util::content_disposition`: an ASCII `filename="..."` fallback with
quotes, backslashes, path separators, `%`, control characters and
non-ASCII characters replaced by `_`, followed by the full name as
`filename*=UTF-8''...` (RFC 5987 percent-encoding, path separators and
control characters replaced). Names over 255 bytes are shortened, keeping
the extension. The headers shown above carry both parameters.

## Changelog

- **v1** (2026-09-29, WP-2.1) — initial shape.
- **notes v1** (2026-09-30, WP-5.1) — notes export (`folio-notes-export` v1).
- **v1, additive** (2026-10-02, WP-8.4) — `page_hash` on `progress` rows and
  `markers` (also in the notes export's JSON form). No version bump.
- **v1, additive** (2026-11-24, linked reading lists) — `reading_list_links`
  and `reading_list_breaks` sections; `entry_kind = list` collection
  entries with a `list` ref. No version bump.
- **v1, additive** (2026-11-25, linked reading lists 2.0) —
  `reading_list_skips` section. No version bump.
- **v2** (2026-12-27, page line) — `preferences.default_page_strip` is gone
  with the page strip; `preferences.reader_page_line` replaces it.
