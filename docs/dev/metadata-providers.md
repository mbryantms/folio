# Metadata providers

The metadata-providers subsystem fetches series + issue metadata from
external sources (ComicVine, Metron, and — since WP-6.1 — the Grand
Comics Database), ranks candidates
against your local entities, and applies the chosen match back to the
DB with full provenance tracking.

This document is the developer-facing architecture reference. For
operator-side tuning (API keys, weekly refresh, troubleshooting),
see [`metadata-operator-guide.md`](metadata-operator-guide.md). For
the M0 schema changes that made this possible, see
[`schema-restructure.md`](schema-restructure.md). For the follow-up
plan that inverts the canonical-source-of-truth from DB to archive
XML (per-library opt-in flag, drift surfacing, flush button), see
[`metadata-sidecar-writeback.md`](metadata-sidecar-writeback.md).

## Layering

```
┌────────────────────────────────────────────────────────────────┐
│ HTTP surface                                                   │
│   /series/{slug}/metadata/{search,candidates,apply,…}          │
│   /admin/metadata/{dashboard,runs,auto-synced,phash-backfill}  │
└──────────────────────┬─────────────────────────────────────────┘
                       ▼
┌────────────────────────────────────────────────────────────────┐
│ jobs/metadata_search + jobs/metadata_apply (apalis workers)    │
│  - per-entity Redis coalesce gate (SET NX EX)                  │
│  - dispatch into orchestrator + apply                          │
└──────────────────────┬─────────────────────────────────────────┘
                       ▼
┌────────────────────────────────────────────────────────────────┐
│ metadata/orchestrator                                          │
│  - run lifecycle (metadata_run, metadata_run_candidate)        │
│  - fan-out per enabled+configured provider                     │
│  - matcher::score_*_with_phash → rank → persist                │
└──────┬─────────────────────────────────────────┬───────────────┘
       ▼                                         ▼
┌──────────────────┐   ┌──────────────────────────────────────────┐
│ metadata/        │   │ metadata/cache + metadata/rate_limit     │
│  provider impls  │   │  - TTL-bounded GenericMetadata cache     │
│  (comicvine.rs,  │   │  - Redis token bucket per provider       │
│   metron.rs)     │   │  - velocity cap (CV 1/sec, Redis-shared) │
└──────────────────┘   └──────────────────────────────────────────┘
                       ▼
┌────────────────────────────────────────────────────────────────┐
│ metadata/apply + metadata/diff                                 │
│  - apply: writes scalar columns + junctions + external_ids +   │
│    field_provenance + cover (apply_cover); per-entity audit    │
│  - diff: same fetch path, no writes — drives M5 preview pane   │
└──────────────────────┬─────────────────────────────────────────┘
                       ▼
┌────────────────────────────────────────────────────────────────┐
│ metadata/writers                                               │
│  - single audited DB write surface                             │
│  - upsert_person/character/team/…/publisher/imprint/universe   │
│  - set_external_id (user-precedence rule)                      │
│  - apply_cover (writes issue_cover row + phash)                │
└────────────────────────────────────────────────────────────────┘
```

## Provider abstraction

Every concrete provider implements the [`MetadataProvider`][provider]
trait. The trait's only shape Apply jobs see is `GenericMetadata` —
the CV-or-Metron dialect dies at the client boundary. Adding a new
source means writing one client struct + one trait impl + adding the
prefix to [`Source::from_str`][source-fromstr] in
`crates/server/src/metadata/identifier.rs`.

Providers don't compete; they stack. The orchestrator fans out
sequentially in priority order (currently Metron → ComicVine → GCD,
hard-coded in [`build_providers`][build-providers]) and merges
ranked candidates across all of them. A single search may return
Metron's `Saga (2012, Image)` *and* CV's `Saga (2012, Image)` as
separate candidates — the user picks which provenance to trust.

## Rate limiting

Two layers stacked, with different jobs:

```
user click → [METADATA_FETCH governor: per-IP] → enqueue job
                                                         ↓
                                                apalis worker
                                                         ↓
                                  [Redis token bucket: per-provider]
                                                         ↓
                                                outbound HTTP call
```

- **Per-IP governor** — `tower_governor`, 30 req/min/IP, gates the
  user-triggered API endpoints. A single misbehaving client can't
  fill the job queue.
- **Per-provider Redis token bucket** — Lua-script atomic decrement +
  TTL refresh. Keys: `metadata:bucket:comicvine:hour:<resource>` (200
  each for `volumes` / `search` / `issues` / `volume` / `issue` — CV's
  limit is per resource), `metadata:bucket:comicvine:sec` (1, the
  velocity cap), `metadata:bucket:metron:min` (20), `metadata:bucket:metron:day`
  (5,000), `metadata:bucket:gcd:hour` (100), `metadata:bucket:gcd:day`
  (2,000). Survives restarts (the bucket state lives in Redis, not
  in-process); shared across replicas. When a provider answers 429
  (or ComicVine's status 107) the client drains the matching local
  bucket for the response's `Retry-After`, so other workers park on
  the local bucket instead of each spending a request to learn the
  same thing.
- **Metron's counters correct the local ones.** Every Metron response
  carries `X-RateLimit-{Burst,Sustained}-{Remaining,Reset}`;
  `rate_limit::sync` lowers the matching local bucket to the reported
  count and makes it expire at the reported reset (+1 s). The local
  count alone ran ahead of Metron's: its window starts at a different
  moment, retries were not counted, and another tool can share the
  account. That drift is what produced the 429s Metron warned about
  (2026-11-29). After a 429 the exhausted bucket stays closed until the
  later of `Retry-After` and that window's reset.

Workers reserve N tokens before each HTTP call. Token-bucket deny
requeues the job with `backoff = quota_resets_at - now + jitter`.

### HTTP resilience (WP-2.9)

Both clients send through
[`metadata::http::send_with_retry`](../../crates/server/src/metadata/http.rs):

| Concern | Behaviour |
|---|---|
| Client build | `build_client`: `connect_timeout(10s)`, total `timeout(30s)`, `redirect(Policy::limited(2))`, provider user-agent. |
| Retry | Transport errors + 5xx retried up to 3× (4 attempts) with jittered exponential backoff — 200 ms base, 5 s cap, ×0.5–1.0 jitter. **4xx is never retried.** A retry whose backoff would end after the per-call deadline (75 s) is skipped. |
| Body cap | 8 MiB, enforced on `Content-Length` *and* on streamed bytes → `InvalidResponse`, not retried. |
| `Retry-After` | Parsed on 429 (delta-seconds or HTTP-date) into `QuotaExceeded { retry_after_secs }`; fallback 60 s (CV `status_code=107`: 3600 s). |
| Budget | Metron's `X-RateLimit-{Burst,Sustained}-{Limit,Remaining,Reset}` → [`metadata::budget`](../../crates/server/src/metadata/budget.rs), stored in Redis `metadata:budget:<provider>` after every response; `metadata:last_error:<provider>` records the last failure (cleared on success). ComicVine's budget is derived from the local hourly bucket. |
| Auth (Metron) | `MetronAuth::from_config`: `Authorization: Bearer <token>` when `metadata.metron.api_token` is set, else Basic. |
| Auth (GCD) | `GcdCredentials::from_config`: HTTP Basic from `metadata.gcd.username` + `metadata.gcd.password` (both required — the anonymous tier is 30 req/h). |
| Budget (GCD) | No budget headers upstream; the bar is the local `gcd:day` bucket (2,000/day = the upstream user throttle). 429 carries DRF's `Retry-After`. |

Every attempt takes a slot: the caller reserves before the first, and
`send_with_retry`'s `gate` reserves again before each retry (a retry is
a request the provider counts). With no slot left the loop stops and
returns the failure it was about to retry.

### Cache tables

| Table | Key | Payload | TTL |
|---|---|---|---|
| `metadata_cache` | `(provider, entity, external_id)` | normalized `GenericMetadata` JSON + `schema_version` (`cache::CACHE_SCHEMA_VERSION`, 2 since WP-7.8; a row of another version is a miss) + `etag` / `last_modified` validators | 24 h issue / 168 h series (settings) |
| `metadata_cover_hash` | provider image `url` | `phash` / `dhash` / `ahash` | 30 days |

`cache::get_or_revalidate` is the single-flight read path for detail
fetches: an expired row with validators is sent as
`If-None-Match` / `If-Modified-Since` via
`MetadataProvider::fetch_*_conditional`; a `304` refreshes `fetched_at`
and serves the stored body. Providers without conditional support
(ComicVine) use the trait default, which never yields a 304. Metron
supports `Last-Modified` on *detail* endpoints only — list endpoints
are always full fetches upstream.

`phash::fetch_and_hash_cover` reads `metadata_cover_hash` first and
fetches through one pooled `ssrf::shared_public_client` (DNS answers
vetted by the client's resolver, redirect hops by its policy) — the
per-fetch client + re-download per search are gone.
When a provider is quota-denied the run parks `awaiting_quota` with
what the other providers already produced stashed — see
"Provider-complete search" below; the dialog renders a "waiting for
<provider> quota" state instead of "failed".

Worker concurrency is intentionally bounded to 1 per job type — the
ComicVine 1-req/sec velocity cap is a Redis bucket every client shares
(the search, apply and coverage workers and the API handlers all pace
through it) and running
multiple search workers concurrently gains nothing on the happy
path while risking burst-deny.

## Run lifecycle

Every search creates a `metadata_run` row with status `queued`. The
worker flips it to `searching` on pickup. Each per-provider call's
ranked results land as `metadata_run_candidate` rows (ordinal 0 =
best match). When all providers finish, status → `completed` and
`finished_at` stamps. Errors → `failed` + `error_summary`. A
quota-denied provider → `awaiting_quota` + `resume_after` with the
partial results stashed (next section).

### Provider-complete search

Every searched entity is guaranteed a query to **each** configured
provider, while still respecting the local quota buckets. The run row
carries `provider_status` — one
[`metadata::provider_status::ProviderStatus`](../../crates/server/src/metadata/provider_status.rs)
per provider in `metadata_run.providers`:

| state      | meaning                                                                 |
| ---------- | ----------------------------------------------------------------------- |
| `pending`  | not asked yet (queued / the job never reached it)                       |
| `answered` | searched; `candidates` = how many it contributed (`0` = real no-match)  |
| `quota`    | the local bucket denied the call — the provider is **owed** a query     |
| `failed`   | hard error (transport / 5xx); not retried, the gap is flagged           |

The search loop (`orchestrator::run_series_search_with` /
`run_issue_search_with`) only asks providers whose status is still
owed (`pending` / `quota`) and records each outcome. `settle_search`
then closes the run one of three ways:

1. **Any provider is `quota`** → `provider_status::park_awaiting_quota`:
   status `awaiting_quota`, `resume_after = now + min(retry_after)`,
   and `metadata_run.partial_results` holds a `PartialSearch` — the
   ranked candidates the answering providers produced, the batch
   lookup notes, the year-gate flag, and the serialized search job
   (`SearchOpts::job_payload`). Nothing is finalized: no candidate
   rows, no `metadata_match_outcome`, so nothing can be classified or
   auto-applied off a partial provider set.
2. **No provider answered and one failed hard** → `failed` (the
   pre-existing rule).
3. Otherwise → `finalize_run` with the statuses persisted and the
   stash cleared. A provider that failed while others answered is
   recorded `failed`, not hidden.

The resume sweep ([`jobs::metadata_resume`](../../crates/server/src/jobs/metadata_resume.rs),
once a minute) picks parked runs past `resume_after`, requires that
**every owed provider** has budget (one quota snapshot per provider
per tick), and re-queues the **stashed job on the same run id**
(`jobs::metadata_search::resume_parked_run`, after re-taking the
entity's in-flight slot). The orchestrator loads the stash, asks only
the owed providers and merges — the providers that already answered
are never re-spent. A parked row that predates the stash (no job)
falls back to the old path: a fresh run under the same batch, parked
row dropped.

Surfaces:

- `GET …/metadata/candidates` → `provider_status`; the match dialog
  shows "All 3 providers matched" / "1 of 3 providers matched · Metron
  awaiting quota, GCD failed" and, while parked, which providers it is
  waiting for.
- `GET /metadata/batch/{id}` → each child row's `providers` (the Review
  queue renders `ComicVine ✓1 · Metron ✓1 · GCD —` under the label,
  warning-toned when partial) and `aggregate.partial` (searched
  children where some provider never answered).
- **Auto-apply gate**: `jobs::metadata_search::auto_apply_eligibility`
  refuses a run unless `provider_status::all_answered` — a strong match
  with a failed provider stays in Review, flagged, rather than landing
  one provider's ids as if the match were complete.

The candidate rows survive the run, so the UI can re-render the
ranked list without re-fetching. Per-entity Redis coalesce keys
(`metadata:search:series:{id}` / `metadata:search:issue:{id}`,
`SET NX EX 60s`) collapse rapid re-clicks while one run is in
flight.

`metadata_run.query` starts as the serialized `StoredQuery` (the
*effective* facts the run searched with) and gains small notes via
`orchestrator::annotate_query` (WP-2.8): `overrides` (which fields
the user replaced for that run), `year_gate_relaxed` (the hard year
gate emptied the list and the cover-aware re-score ran), and `lookup`
(`{source, external_id, url?}` — the run came from
`POST …/metadata/lookup`, which fetches one provider record through
`apply::fetch_*_detail` and persists it via
`orchestrator::finalize_lookup_run` as a single HIGH candidate with
`score_breakdown.lookup = true`, deliberately without a
`metadata_match_outcome` row). `GET …/metadata/candidates` surfaces
all of it as `query: SearchQueryView`.

## Matching engine

The matcher's architecture inverted in `matching-accuracy-1.0` M4 —
cover-pHash is now the **primary** bucket discriminant, not a small
bonus on top of text scoring. See
[`docs/dev/matching-accuracy.md`](matching-accuracy.md) for the
full pipeline + operator-knob inventory; the short version lives
here.

`matcher::score_*_with_phash` produces a `Score` with text-only
components + the raw cover Hamming distance:

| Component       | Weight | Sources |
|-----------------|--------|---------|
| name            | 45     | sanitize_title + Ratcliff/Obershelp similarity (M2) |
| year            | 20     | exact match=1, off-by-one=0.75, NULL=0.5 |
| publisher       | 15     | sanitize_title equality + substring credit; NULL=0.5 |
| issue_number    | 15     | issue queries only; series queries collapse to 0 |
| volume          | 5      | reserved (providers don't return this in search) |
| cover_hamming   | —      | M4: raw bit-distance, NOT folded into `total` |

`Score::bucket()` consults `cover_hamming` FIRST. The ComicTagger
ladder (lifted verbatim):

| Cover Hamming                       | Bucket                                                       |
|-------------------------------------|--------------------------------------------------------------|
| 0–8 (`STRONG_SCORE_THRESH`)         | HIGH — cover decides regardless of text                      |
| 9–16 (`MIN_SCORE_THRESH`)           | MEDIUM (primary cover)                                       |
| 9–12 (`MIN_ALTERNATE_SCORE_THRESH`) | MEDIUM — tighter when winning cover came from an alternate   |
| 17+                                 | LOW (cover veto sinks even a perfect text match)             |
| `None` (no phash on either side)    | text fallback at operator thresholds                         |

Text-fallback thresholds are operator-tunable:

- `metadata.auto_apply_threshold` — HIGH cutoff. Default 80 (was
  hardcoded 95 pre-M1; unreachable for series scoring with text
  ceiling of 90).
- `metadata.match_medium_threshold` — MEDIUM cutoff. Default 60.

**Variant covers (M5)**: `score_*_with_phash` takes
`candidate_cover_phashes: &[Option<i64>]` — slot 0 is the primary
cover, slots 1.. are alternates. The matcher picks the minimum
Hamming and flags `Score::matched_via_alternate=true` when the
winner came from a non-primary slot, which routes the bucketer
through the stricter alternate ceiling.

**Gap-to-next-best guard (M4)**:
`orchestrator::finalize_ranking` looks at the top two
cover-Hamming candidates after sort — if both are HIGH-eligible
(≤ 8) but within 4 bits of each other (`MIN_SCORE_DISTANCE`), the
winner downgrades to MEDIUM. Two near-identical covers in the same
candidate set means we can't be confident which is right — the
user picks explicitly.

**Pre-filter (M3)**: `orchestrator::pre_filter_series` drops
candidates BEFORE scoring on (a) hard year gate
(`cand > local + 1`) and (b) per-library
`metadata_publisher_blacklist`. Pre-M3 these scored Medium because
the year/publisher components gave partial credit; the gate now
removes them outright.

Local phash comes from `issue_cover` (preferring
`source_provider='archive_extracted'` over provider-applied rows so
user-pinned images win over potentially-wrong prior matches).
Candidate phashes are computed on-the-fly from
`SeriesCandidate.cover_image_url` + `alternate_cover_urls` via a
parallel fan-out — see `fetch_phashes_per_candidate` in
`orchestrator.rs`. Capped at
`metadata.alternate_cover_fetch_cap` URLs per candidate (default
3, settable to 0 to disable variant fetching).

**Cover page selection (M6)**: the scanner stamps
`issue.cover_page_index` from ComicInfo's
`<Page Type="FrontCover" Image="N"/>` marker when present;
defaults to 0 (page 0) otherwise. Both the post-scan thumbnail
worker and the phash pipeline read this column so multi-cover
archives surface the right image to the matcher instead of always
the first page.

## Apply pipeline

`apply::apply_series` / `apply::apply_issue` walk every field defined
in `MetadataField` and decide per-field whether to write. The
single source of truth for the decision is
[`apply::should_apply`](../../crates/server/src/metadata/apply.rs):

```rust
fn should_apply(db_has_value, provenance, field, args) -> bool {
    if args.selected_fields.as_ref().is_some_and(|s| !s.contains(field.key())) {
        return false;  // M5 preview pane opt-in
    }
    if provenance[field] == "user" && !args.override_user_edits {
        return false;  // user-precedence rule
    }
    if !db_has_value { return true; }      // empty cell → fill
    args.mode == ApplyMode::ReplaceAll      // present cell → mode decides
}
```

The same predicate is mirrored in `diff::classify_field` so the M5
preview pane's per-field rows compute the same decision as the
write path.

**Where user pins come from.** A `set_by='user'` row is written by an
edit of the field (issue / series / bulk-metadata PATCH) or by the
issue Metadata tab's **per-field lock**:
`PUT /series/{s}/issues/{i}/field-provenance/{field}` pins the field's
*current* value without editing it (`api/issues.rs::lock_field`, admin
only, audited as `admin.issue.field_pin_set`). The lock goes through
`writers::write_issue_user_pins` with every column key that rolls up into
the field (`writers::issue_lock_column_keys` — a `credits` lock pins
`writer`, `penciller`, … and `credits`; a `number` lock also pins
`sort_number`, which the scanner derives from the number), so the
scanner's column gates and the apply / composer field gates agree.
Lockable fields are `writers::issue_lockable_fields()`: every
`MetadataField` an issue column pin rolls up into, minus the external ids
(their own card), minus `publisher` / `imprint` / `volume` (the composer
writes those from the series row and `apply::sidecar_pin_matches` gates
them on series pins, so an issue lock could not hold under writeback);
covers have no column pin. They are listed on
`MetadataOverviewView.lockable_fields`, the current set in
`locked_fields`, and any other user pin (`black_and_white`,
`cover_page_index`, …) in `other_locked_fields` so the tab can release
it. Unlock is the existing `DELETE …/field-provenance/{field}`
(`writers::clear_issue_user_pin`, which releases `summary` with its
`description` alias and `number` with `sort_number`). A lock
needs no sidecar rewrite in a writeback library: the archive already
carries the value, and the composer keeps the DB value for a pinned
field on the next apply. The UI shows a lock toggle, not who set the
field.

`should_apply == true` for a field → the apply layer routes to the
appropriate writer:

- Scalar fields → `apply_series_updates` / `apply_issue_updates`
  (single SQL UPDATE per entity, batched from a `SeriesUpdates` /
  `IssueUpdates` struct)
- Junctions (credits, characters, teams, …) → `writers::set_issue_*` /
  `set_series_*` helpers that maintain the junction table + the CSV
  read-cache columns on the parent
- External IDs → `writers::set_external_id`
- Covers → `writers::apply_cover` (writes bytes + issue_cover row +
  per-cover phash)

### Chosen primary cover (a variant as the cover)

An admin can make one of an issue's provider variant covers its primary
cover: `POST /series/{s}/issues/{i}/cover/variant/{variant_id}`
(`api/cover_pick.rs`, audited `admin.issue.cover.variant.set`) →
`writers::set_user_primary_cover`. It copies the variant's image (the
stored file, else a fetch through `writers::fetch_cover_bytes`) into a new
active `primary/0` `issue_cover` row, hashes computed at write time, and in
the same transaction writes a `cover.primary` `field_provenance` row with
`set_by='user'`. The displaced primary is deactivated (a provider or
legacy row) or deleted with its file (an earlier pick), so an issue has at
most one chosen row. The variant row itself is untouched, so it stays in
the gallery (and a later variant refresh may replace it without affecting
the copy).

- **Precedence.** `apply_cover` refuses to replace a pinned primary unless
  `CoverWrite::override_user_pin` (the apply's admin-only
  `override_user_edits`); with the override, the pick row and its pin are
  deleted and the provider cover takes the slot. The DB-direct apply
  checks the pin first and skips the download (`cover_skipped_reason =
  "user_pinned"`); the sidecar apply defers no cover over a pin, and the
  rewrite job's deferred write (`PrimaryCoverWrite.override_user_edits`)
  goes through the same writer guard, so a pick made after an apply was
  queued also survives.
- **Writeback libraries.** The primary cover is an `issue_cover` row there
  too (see `metadata-sidecar-writeback.md`, "Primary cover"), so a pick
  never touches the archive and no sidecar rewrite runs.
- **Thumbnails.** While the pin and an active stored row exist
  (`writers::user_primary_cover`), the cover thumbnail (cards, issue
  header, OPDS) is encoded from the chosen image instead of the archive's
  cover page, in the post-scan worker and on the inline cold path
  (`thumbnails::chosen_cover_bytes` / `encode_chosen_cover`). The
  `archive_extracted` hashes stay archive-sourced, since the matcher
  compares the file's own cover. The endpoint wipes the cover thumbnail
  and queues the cover job, exactly as the page pick does.
- **Revert.** `DELETE /series/{s}/issues/{i}/cover/variant`
  (`writers::clear_user_primary_cover`, audited
  `admin.issue.cover.variant.clear`) deletes the pick and its pin and
  reactivates the newest inactive non-`archive_extracted` primary (the
  provider cover the pick displaced); the thumbnail renders from the
  archive page again. `GET /issues/{id}/covers` reports
  `variant_cover_chosen` so the gallery can offer "Use page cover". The
  page pick (`PATCH …/cover {page_index}`) runs the same revert first, so
  the chosen page is what shows.

After every successful write, `write_provenance_for_applied` emits
one `field_provenance` row per applied field with
`set_by=SetBy::Provider(source)` + the provider's external id.

### Credit roles: one canonical form (WP-8.1)

Three role vocabularies meet at the credit junctions:

| Layer | Spelling | Example |
| --- | --- | --- |
| Provider mappers (`CreditCandidate.role`) | ComicInfo PascalCase via `provider::canonicalize_role`, else the raw role lowercased | `Writer`, `CoverArtist`, `journalist` |
| MetronInfo XML `<Role>` | the schema's `roleValues` enumeration | `Writer`, `Cover`, `Ink Assists` |
| **Storage** (`issue_credits.role`, `series_credits.role`), the per-role CSV rebuild, filters, saved views, `/creators`, the web UI | **lowercase snake_case** | `writer`, `cover_artist`, `ink_assists` |

[`writers::set_issue_credits`](../../crates/server/src/metadata/writers.rs)
is the single write surface for provider credits and folds every role
through
[`provider::canonical_credit_role`](../../crates/server/src/metadata/provider.rs):
each known spelling (`Writer`, `Script`, `penciler`, `Artist`, `Cover`,
`Cover Artist`, `CoverArtist`, `Editor In Chief`, `colourist`, …) maps to
one of the eight keys (`writer`, `penciller`, `inker`, `colorist`,
`letterer`, `cover_artist`, `editor`, `translator`); any other role is
kept, lowercased and snake_cased. The function is idempotent. The
scanner already writes the eight keys (`CreditRole::as_str`).
`set_issue_credits` also stores the creator's **name** in the junction's
`person` column (the scanner does the same; `/creators`, `/people`, the
saved-view credit filters and the `series_credits` rollup key on it) and
dedupes `(role, person)` pairs.

Before WP-8.1 the apply wrote `Writer` rows with the person UUID in
`person`: the lowercase CSV rebuild never matched them, so a
non-writeback apply left `issues.writer` & co. empty (writer filters and
search missed the issue), and the series rollup then minted a "ghost"
`person` named with that UUID. Migration
`m20270601_000001_canonical_credit_roles` canonicalizes existing rows in
both junctions (same table in SQL — keep the two in sync), restores
names, drops the rows that collide after normalization, rebuilds the
eight CSV columns of the affected issues only, and deletes unreferenced
ghost people. Its `down` is a documented no-op (the old spellings aren't
recoverable). Tests: `metadata_apply.rs::apply_issue_canonicalizes_pascal_case_roles_and_fills_the_csv_cache`,
`migration_canonical_credit_roles.rs`, `provider::tests::canonical_credit_role_folds_every_spelling_onto_the_storage_key`.

### Metron links: `associated`, `alt_names`, reprints (WP-7.8)

Before WP-7.8 the Metron mapper read series `associated` entries as
`{id, name}`. The wire shape is `[{"id": 123, "series": "Saga (2012)"}]`,
so every entry deserialized with `name = None`: the list was always
empty, and the code fed it into `aliases` (wrong meaning anyway:
associated entries are *other* series). Now:

- `associated` → `GenericMetadata.related_series: Vec<ProviderSeriesRef
  { source, id, label, name, year, url }>` (the label's trailing
  "(YYYY)" becomes `year`). Untyped and symmetric upstream (a Django
  self-M2M). The series apply records them as external relationship rows
  (`relationships::external::record_provider_links`, called from
  `write_series_scalar_fields`, so the DB-direct **and** the sidecar
  writeback paths both do it) and the suggestion engine turns links
  between local series into suggestions. See
  `docs/dev/series-relationships.md` ("Provider links and external
  targets").
- `aliases` come from Metron's real alias field, `alt_names: [str]`
  (part of the series detail payload, no extra request).
- Issue `reprints` (`[{"id": 456, "issue": "Saga (2012) #1"}]`) were
  already parsed into `ReprintCandidate` but `writers::set_issue_reprints`
  had no caller, so `issue_reprints` stayed empty. The issue apply now
  writes them (`MetadataField::Reprints`):
  - **Decision** (`apply::reprints_should_apply`): the `should_apply`
    matrix — a `user` pin on `reprints` is sacred unless
    `override_user_edits`, `fill_missing` keeps an existing set — but
    **not** gated by `selected_fields`: reprints have no preview-pane row
    (like external ids they're additive provider data), so a preview
    selection would otherwise always drop them.
  - **Resolution** (`writers::reprint_specs`): each reprinted issue is
    matched to a local issue through `external_ids` (its Metron id) or the
    **id bridge** (the provider's cached detail of that issue in
    `metadata_cache` lists its `cv_id` / `gcd_id`, and a local issue is
    matched under one of them). No network. The label is always kept, and
    the provider id goes to `issue_reprints.reprinted_source` /
    `reprinted_external_id` so a row whose issue isn't local yet resolves
    later (`writers::resolve_pending_reprints`: from the
    `set_external_id` hook when the issue gains that id, and before every
    relationship-suggestion run).
  - **Writeback libraries**: neither ComicInfo nor MetronInfo carries
    reprints, so they're metadata-only rows like variant covers — the
    sidecar apply decides them and hands them to the rewrite job in
    `PostRewriteWrites.reprints` (+ `reprints_source`); the job writes
    them only after the XML is in the archive. The scanner never touches
    `issue_reprints`.
  - **Composite applies** take reprints from the most-preferred included
    provider that has any (only Metron today) and union `related_series`
    by `(source, id)`, attributing provenance to the donor.
- Not ComicInfo / MetronInfo fields: no composer
  (`sidecar_compose.rs`), parser or scanner-ingest change — the CLAUDE.md
  "new metadata field" checklist doesn't apply.
- `CACHE_SCHEMA_VERSION` is **2**: payloads cached by the old mapping
  (empty `related_series`, `associated` as aliases) are misses and get
  re-fetched.
- After a successful series apply (and an issue apply that wrote
  reprints DB-direct) the apply queues a relationship-suggestion run for
  the library (`apply::queue_relationship_suggest`, deduped per library);
  the writeback path's scoped rescan queues it for issue applies.

GCD's REST API exposes no series bonds or reprint links (they exist only
in its database dump) and ComicVine has no volume-to-volume links, so
WP-7.8 reads links from Metron only. GCD bonds are deferred until the
API serves them; GCD notes are not text-mined.

## Diff / preview pane

The M5 preview pane fetches `GET /series/{slug}/metadata/proposed-diff?run_id=…&ordinal=…&mode=…&override_user_edits=…`.
This re-runs the same logic as `apply` up to (but not including) the
write step, returning `DiffResp { rows, external_id_conflicts,
external_ids_new, changes_count }`. Each row carries:

- `current_value` + `proposed_value` (string-formatted regardless of
  underlying type — the UI renders uniformly)
- `decision` (`would_fill` / `would_replace` / `no_change` /
  `blocked_by_user` / `skipped_fill_missing_has_value` / `no_incoming_value`)
- `current_set_by` + `current_set_at` (provenance from
  `field_provenance` — drives the "Currently set by Metron, 2
  days ago" tooltip)

External-IDs conflicts (user-pinned `external_ids` row disagrees with
the candidate's value) surface separately so the preview can render a
per-source "Keep mine / Use theirs" toggle. The user's choices come
back to apply as `selected_fields: Vec<String>` + `override_external_id_sources: Vec<String>`.
Apply itself is admin-only (audit 2026-11 E16), and a non-empty
`override_external_id_sources` also trips `AdminGatedOverride` like
`override_user_edits` (E13); readers see the conflicts read-only.

The diff endpoint shares the provider detail-fetch cache with apply
(`metadata_cache` table; TTL 24h for issues, 168h for series), so
opening the preview pane is cheap after the first time.

## Scanner integration

The scanner reads metadata from two on-disk sources at ingest time:

- **ComicInfo.xml** — the de facto standard, written by Mylar3 /
  ComicTagger / metron-tagger. Per-issue fields land directly on
  the issue row.
- **MetronInfo.xml** — newer schema with richer creator credits +
  multi-source IDs. MetronInfo wins on overlapping fields (`§4.4`).

M8 extended this with two cross-source ingest paths:

1. **Full MetronInfo ID propagation** — MetronInfo's `<ID source="...">`
   list (`{"metron": ..., "comicvine": ..., "gcd": ..., "marvel": ...,
   "locg": ...}`) becomes one `external_ids` row per source with
   `set_by='metroninfo'`. Pre-tagged libraries land already-matched
   for every source the tagger knew.

2. **Folder-name identifier tags** — `[cv-12345]`, `[metron-67890]`,
   `[gcd-…]` etc. in the series folder name become `external_ids`
   rows with `set_by='scanner_folder_tag'`. Source prefixes are
   resolved through `Source::from_str` so adding a new alias works
   without touching the parser. Mixed-case is tolerated; unknown
   prefixes are silently dropped.

Both paths protect user-pinned values via `set_external_id`'s
precedence rule — rescanning a folder whose tag changed never
overwrites a value the user pinned by hand.

### Search triggers

Every series / issue search is a `metadata_run` row whose
`trigger_kind` records what started it. All of them enqueue through
`jobs::metadata_search::enqueue_series_search` / `enqueue_issue_search`
or the API handler's equivalent, so they share the per-entity Redis
in-flight slot, the provider rate limits and the quota park + resume.

| `trigger_kind` | Started by | Auto-apply eligible |
|---|---|---|
| `manual` | "Match this series…" / issue Fetch metadata, and the selection-toolbar bulk fetch (its batch is held for review) | never |
| `bulk_action` | the library refresh endpoint (`POST /libraries/{slug}/metadata/refresh`, series scopes + issue-level pass) | yes, when the library opts in |
| `weekly_refresh` | the weekly cron (series scopes + issue-level pass) | yes, when the library opts in |
| `scanner` | a library scan that **created** series, when `libraries.auto_search_new_series` is on (audit 2026-11 N-M9) | yes, when the library opts in |

The scanner trigger lives in
[`library/scanner/auto_search.rs`](../../crates/server/src/library/scanner/auto_search.rs),
called from the scan's `finalize_run`. It searches only series whose
identity resolution returned `Created` in that scan (tracked in the
in-process, non-serialized `ScanStats::created_series_ids`). It re-reads
the library flag at finalize, and skips removed / paused series, series
with no active issue, series that already have a series-level
`external_ids` row (the `unmatched` refresh rule — folder tags and
sidecar ids land during the scan), and any series with a run still
`queued`, `searching` or `awaiting_quota`. It queues in creation order
within a rolling budget of `SCAN_AUTO_SEARCH_CAP` (50) scanner-triggered
series runs per library per `SCAN_AUTO_SEARCH_WINDOW_HOURS` (24), counted
from `metadata_run` rows, so watcher-split imports share one budget. The
remainder stays unmatched for an unmatched-scope library refresh or the
weekly refresh (both oldest first, 200 per call). A cancelled scan queues
nothing. Throttling is a budget rather than staggered scheduling: the
search workers and provider buckets already pace the queued jobs, and the
budget bounds the quota a first import can spend.

## Weekly refresh + bulk dispatch

`metadata.weekly_refresh_enabled = false` by default. When operators
opt in, [`scheduler::register_metadata_weekly_refresh`](../../crates/server/src/jobs/scheduler.rs)
fires on the configured cron (default `0 0 4 * * 0` = Sunday 04:00 UTC),
walks every library, and runs two scope fan-outs per library:

1. **Recent** — series with a published issue inside `metadata.weekly_refresh_window_days`
   (Mylar pattern; default 14)
2. **Stale** — series where `last_metadata_sync_at` is null or older
   than `metadata.stale_after_days` (default 180)

Each scope is bounded by `REFRESH_BATCH_CAP = 200` per library per
fire; operators re-trigger via `POST /libraries/{slug}/metadata/refresh?scope=stale|unmatched|all|recent`
to drain larger backlogs. The per-entity coalesce gate dedupes
overlap between the two scopes automatically.

Both also run the opt-in **issue-level refresh** after the series
scopes (`metadata.issue_refresh_enabled`, off by default) — see
[Coverage tie-ins](#coverage-tie-ins) below.

## Cover-image perceptual hashing

[`metadata/phash`](../../crates/server/src/metadata/phash.rs)
computes three complementary 64-bit hashes on every cover:

- **phash** (DCT-II) — the workhorse. Robust to JPEG re-encode + resize.
- **dhash** (gradient) — cheap. Catches contrast variations.
- **ahash** (average) — baseline cross-validator.

Hashes are written:
- At apply time → `writers::apply_cover` decodes the provider cover
  bytes + writes all three hashes alongside the row
- At scan time → the post-scan thumbnail job decodes the on-disk
  cover + upserts an `archive_extracted` `issue_cover` row with the
  hashes

`POST /admin/metadata/phash-backfill` walks NULL-phash rows + decodes
the local bytes + writes hashes. Bounded to 500 per call; operators
re-click for larger backlogs.

The orchestrator uses these for ranking — see "Matching engine"
above. Future use: a deduplication sweep that finds near-duplicate
issues by phash similarity.

## Grand Comics Database (WP-6.1)

[`metadata/gcd.rs`](../../crates/server/src/metadata/gcd.rs) speaks the
read-only Django REST API at `https://www.comics.org/api/`. It is the
third provider and the least like the others. Everything below was
checked against GCD's published OpenAPI schema
(`/api/schema/?format=json`, rendered at `/api/schema/redoc/`) and live
responses on 2026-10-01.

- **Endpoints.** Series search is `GET /api/series/name/{name}/[year/{year}/]`
  (`icontains`, sorted by name). The exact-year route runs first; the
  name-only route runs only when the year route has no exact-name hit.
  Each route reads a second page only while no exact-name hit has
  turned up (`SEARCH_PAGE_CAP = 2`), and exact names sort first before
  the result is truncated. Broad issue search is
  `GET /api/series/name/{name}/issue/{number}/[year/{key-date year}/]`,
  widened to the year-less route when the year route has no non-variant
  row. Narrowed issue search reads `/api/series/{id}/overview/`. Details
  are `/api/series/{id}/`, `/api/issue/{id}/`, `/api/publisher/{id}/`.
  Relations are hyperlinks; ids are parsed out of them.
- **Names with `/`.** GCD's Apache front end returns 404 for an encoded
  slash (`Batman%2FSuperman`), so a slashed title searches on its longest
  slash-free fragment (`search_name`). `icontains` still finds the
  series, and the matcher scores the full name.
- **Tolerant parsing.** GCD says its API fields may change, so the
  client reads `serde_json::Value` through alias lists (`str_field`,
  `int_field`, `entity_id`) instead of typed structs. A renamed field
  falls through to its alias (or `None`), a re-typed scalar is coerced,
  an unknown field is ignored, an item with no recoverable id is
  skipped, and a missing `results` envelope reads as "no results".
  Only a non-JSON body is `InvalidResponse`. The schema even
  disagrees with the wire: `longest_story` is declared a string but is
  a `Story` object. `tests/gcd_client.rs::renamed_and_unknown_fields_still_parse`
  pins this behaviour.
- **Free-text credits.** GCD stores credits per *story* as text
  (`"Stan Lee (signed as …); Sol Brodsky ? (see notes)"`). The client
  maps `comic story` script/pencils/inks/colors/letters/editing onto
  the ComicInfo roles, the `cover` story's pencils/inks onto
  `CoverArtist`, and issue-level `editing` onto `Editor` only when the
  annotation names an editor. Production staff such as
  `(publisher)` and `(art director)` are dropped. Placeholders (`None`,
  `[none]`, `?`, `typeset`, `various`, `anonymous`) and uncertain
  credits (a trailing `?` or a `(?)` group) are left out. `[as Pen Name]`
  and `(signed as …)` keep the real name. Characters parse
  `Team [Member [Alter ego]; …]; Character (first appearance)`. A
  bracket group with several members makes its head a **team**.
  `(first appearance)`, `(first full appearance)` and `(introduction)`
  set the first-appearance flag. A plain `(death)` note sets
  died-in-issue; `(death in flashforward)` does not.
- **Request economy.** There are three Redis caches. The series summary
  and publisher name are kept for 7 days. The **issue index**
  (`id`, `number` and `descriptor` per active issue) is kept for 24 h.
  Search results fill it at no cost, because series search returns full
  `Series` objects. **Overview pages** are also kept for 24 h. A narrowed
  issue search finds the issue's position among the series' distinct
  numbers in the index. That position gives the overview page
  (`position / 50 + 1`), which is read first, then its neighbours, up
  to 3 pages. The candidate (cover URL, dates, main-story title) comes
  from that row, with no issue-detail hydration. Issue details are
  hydrated (at most 2) only if the overview can't place the issue.
  Broad issue search no longer hydrates at all: the `IssueOnly` row
  carries the series id, descriptor and publication date.
- **Variants.** GCD models each variant as its own issue whose
  `variant_of` points at the base. Searches skip variant rows. An issue
  apply looks up same-number siblings in the cached index and fetches
  up to 3 sibling details (`VARIANT_DETAIL_CAP`). A sibling whose
  `variant_of` points back becomes a `VariantCoverCandidate`, with its
  label from `variant_name` and the artist parsed from it when
  unambiguous (`"… Color Cover - Cory Walker"`, `"Cover B by X"`,
  `"Chris Giarrusso Cover"`). Covers are nice to have and can't be
  downloaded anyway, so variant collection runs only while at least 50
  of the hourly 100 requests remain (`VARIANT_BUDGET_FLOOR`).
- **Splitter.** `list_series_issue_numbers` reads the series index
  (variants deduped). That costs one request, or none right after a
  search or series apply; the paginated overview would cost
  `⌈n/50⌉`. GCD splits Fantastic Four (1961) at #416, so range
  detection / coverage maps the legacy #500+ run onto its own GCD series.
- **Covers are unreachable.** Every image URL is on
  `files1.comics.org`, which sits behind a Cloudflare managed challenge
  (`403` + `cf-mitigated: challenge`). The challenge applies to
  server-side fetches and to browser hotlinks, and the schema offers no
  image endpoint. Folio does **not** try to pass the challenge.
  `util::ssrf` classifies the response as `FetchBytesError::Challenged`,
  and [`metadata/cover_block.rs`](../../crates/server/src/metadata/cover_block.rs)
  then marks the host blocked for an hour, logging one `info` line.
  Until the memo expires:
  - cover hashing (`phash::fetch_and_hash_cover`) returns `None` without
    a request, so GCD candidates are cover-less and the matcher falls
    back to text scoring;
  - `writers::fetch_cover_bytes` returns `CoverFetchError::Blocked`,
    mapped to `ProviderError::CoverUnavailable`, which is not retryable.
    "Apply cover" records
    `cover_skipped_reason = "cover_unavailable: …"` and the rest of the
    apply proceeds;
  - variant rows keep their `source_url` with no local bytes.

  `files1.comics.org` stays in the CSP `img-src` allowlist, so hotlinks
  work again if the challenge is lifted. Until then, the web falls back
  to the grey placeholder when a provider image fails
  to load (`<ProviderCoverImage>`, used by the candidate card, compare
  view, cover gallery, cover viewer and entity pages). This applies to
  every provider. The URLs stay in the data, so the memo picks the host
  up again by itself if the challenge is ever lifted.
- **License.** CC BY-SA 4.0. The canonical comics.org links drive the
  attribution footer. The composer's `Notes` audit line stays
  CV/Metron-only, because its wording is the CC-BY-NC-SA one.

### Request cost (before → after this pass)

| Operation | Before | After |
|---|---|---|
| Series search, local year matches GCD | 2 (year + name routes) | 1 (year route has the exact name) |
| Broad issue search (no GCD series yet) | 3–4 (1–2 routes + 2 detail hydrations) | 1–2 (routes only) |
| Narrowed issue search, one issue | 2–5 (series detail + up to 4 details; +1 publisher cold) | 1–3 cold (series detail, unless a search cached the index, + 1 overview page; +1 publisher cold), **0 warm** |
| Match every issue of Invincible (2003), 145 issues | 309 | 4 (1 series + 3 overview pages) |
| Match every issue of Fantastic Four (1961), 416 issues | 1,335 | 10 (1 series + 9 overview pages) |
| Series apply + post-apply coverage (seeded) | 2–3 (series + publisher + the seed's listing) | 1–2 (the listing reads the cached index; + ≤ 4 overview pages for dates) |
| Issue apply | 1 (+0–2 summary cold) | 1 (+0–2 summary cold) + up to 3 variant siblings while ≥ 50 of the hourly budget remain |

All requests still go through the `gcd:hour` (100) and `gcd:day` (2,000)
buckets and the 1 req/s floor.

### Field audit (OpenAPI schema → Folio)

Every path and schema field GCD publishes. "Used" names the Folio
target. Fields that reach `GenericMetadata` flow through
`metadata/writers.rs` (user-precedence rule) on DB-direct libraries, and
through the sidecar composer on writeback libraries.

**Paths**

| Path | Status |
|---|---|
| `/api/series/name/{name}/year/{year}/` | used → series search, first route |
| `/api/series/name/{name}/` | used → series search widening (≤ 2 pages) |
| `/api/series/name/{name}/issue/{number}/year/{year}/` | used → broad issue search, first route |
| `/api/series/name/{name}/issue/{number}/` | used → broad issue search widening (≤ 2 pages) |
| `/api/series/{id}/` | used → `fetch_series`, series summary, issue index |
| `/api/series/{series_id}/overview/` | used → narrowed issue search (24 h page cache) |
| `/api/issue/{id}/` | used → `fetch_issue` (apply/preview), variant siblings, overview-fallback hydration |
| `/api/publisher/{id}/` | used → publisher name (7-day cache) |
| `/api/series/` | deliberately unused: a whole-catalog crawl (100k+ series, thousands of pages, past the daily budget). The name routes cover discovery |
| `/api/publisher/` | deliberately unused: a whole-catalog crawl. Folio only needs publisher names by id |
| `/api/issue/on_sale_weekly/{year}/week/{week}/` | deliberately unused: a global feed (2024 week 10 = 365 issues on 8 pages) of slim `IssueOnly` rows with no number, title or date. No Folio feature consumes upstream new releases: there is no pull list, and the `recent` refresh scope is driven by local files. Narrowing it to matched series would still mean reading every page |
| Pagination envelope `count` / `next` / `previous` | `next` used → page walking. `count` and `previous` deliberately unused, because the walk stops on `next = null` or the cap |

**`Issue`** (`/api/issue/{id}/`)

| Field | Status |
|---|---|
| `api_url` | used → GCD issue id (`external_ids`, canonical comics.org URL) |
| `series_name` | used → `series_name` + `year_began` (`"X (1961 series)"` split) |
| `descriptor` | used → issue-number fallback; variant label fallback |
| `number` | used → `issue_number` |
| `volume` | used → `volume` (positive integers only) |
| `variant_name` | used → `VariantCoverCandidate.label` + parsed `artist_name` |
| `title` | used → `title` (fallback: main story's title) |
| `publication_date` | used → `cover_date` (English month names, plus a day if printed). Year-only and non-English values fall back to `key_date` |
| `key_date` | used → `cover_date` fallback (`YYYY-MM-00` → 1st). The lenient form gives candidates their year |
| `price` | used → `price` (first listed price; comma decimals). The currency has no slot; non-decimal prices (`9d`) are dropped |
| `page_count` | used → `page_count` (`"36.000"` → 36; 0 dropped) |
| `editing` | used → `Editor` credits, plain or editor-annotated names only |
| `indicia_publisher` | used → `publisher` fallback when the series publisher can't be resolved |
| `brand_emblem` | used → `imprint` when it is a distinct line (`Vertigo` under DC). The publisher's own emblem, ≤ 3-character codes and emblems with digits are dropped |
| `isbn` | used → `isbn` identifier (first valid ISBN-10/13, digits only) |
| `barcode` | used → `upc` identifier (UPC-A ± add-on). EAN-13 becomes `gtin`, or `isbn` for a Bookland EAN when no ISBN is recorded |
| `rating` | used → `age_rating`, normalised to the ComicInfo vocabulary (`Rated T+` → Teen, `Parental Advisory` → Teen, `Mature Readers` → Mature 17+, `Explicit` → Adults Only 18+, `Ages 12+` → Everyone 10+, `All Ages` → Everyone). Comics Code text and unknown values → none |
| `on_sale_date` | used → `store_date`, full dates only. A partial `YYYY-MM` would invent a day |
| `indicia_frequency` | deliberately unused: neither ComicInfo nor MetronInfo has a frequency field, and it has no matching value |
| `notes` | used → `notes` |
| `variant_of` | used → variant handling (skipped in searches, grouped into the base's `variants`) |
| `series` | used → `series_external_id` (auto-split, summary lookup) |
| `indicia_printer` | deliberately unused: no Folio, ComicInfo or MetronInfo slot |
| `keywords` | used → `tags` (with the comic stories' keywords) |
| `story_set` | used → per-story mapping, see `Story` |
| `cover` | used → `cover_image_url` (kept as data; downloads blocked, see Covers) |

**`IssueOnly`** (search rows)

| Field | Status |
|---|---|
| `api_url` | used → candidate id |
| `series_name` | used → candidate series name/year; exact-name ordering |
| `descriptor` | used → candidate issue number |
| `publication_date` | used → candidate cover date (month when parseable, else year) |
| `variant_of` | used → variant rows skipped |
| `series` | used → candidate `series_external_id` (auto-split needs no detail probe) |
| `price`, `page_count` | deliberately unused at search: `IssueCandidate` has no slot. The apply reads them from the detail |

**`SeriesOverviewItem`** (`/api/series/{id}/overview/`)

| Field | Status |
|---|---|
| `issue_id` | used → candidate id |
| `number` / `descriptor` | used → candidate issue number (and page matching) |
| `publication_date`, `key_date` | used → candidate cover date |
| `on_sale_date` | deliberately unused at search: `IssueCandidate` has no store date. The apply maps it from the detail |
| `cover_url` | used → candidate `cover_image_url` (data; hashing skipped while the host is blocked) |
| `longest_story` | used → candidate name (story title). Its credits, characters, genre and synopsis have no candidate slot. The apply still needs `/api/issue/{id}/`, because the overview lacks ISBN, barcode, price, rating, editing, the cover story, keywords and variants |

**`Series`**

| Field | Status |
|---|---|
| `api_url` | used → GCD series id |
| `name` | used → `series_name`; exact-name ranking |
| `year_began` | used → `year_began` |
| `year_ended` | used → `year_end` |
| `publisher` | used → `publisher` name (one cached request) |
| `language` | used → `language_code` (lowercased ISO 639) |
| `country` | deliberately unused: Folio, ComicInfo and MetronInfo have no country field, and `language` already carries the locale signal |
| `active_issues` + `issue_descriptors` | used → issue index: `issue_count` (distinct numbers), splitter, overview page estimate, variant siblings |
| `publishing_format` | used → `series_type` (Metron vocabulary: `Ongoing Series`, `Limited Series`, `One-Shot`, `Trade Paperback`, `Hard Cover`, `Graphic Novel`, `Omnibus`, `Annual Series`), `format` (ComicInfo; none for ongoing), and the WP-5.6 matcher hint, which separates the Invincible TPB series from the ongoing one. Its `was …` prefix is deliberately not mapped to `series.status`: status is reconciled from `series.json` / `<Count>` by the scanner, and no provider writes it |
| `binding` | used → format fallback (`hardcover`; `trade paperback`) and hardcover upgrade of a collected format. `softcover` and `squarebound` alone are ignored as ambiguous |
| `color` | deliberately unused: `GenericMetadata` has no black-and-white slot, and ComicInfo `BlackAndWhite` is scanner-owned |
| `dimensions`, `paper_stock` | deliberately unused: physical attributes with no Folio, ComicInfo or MetronInfo field |
| `notes` | used → `GenericMetadata.notes` on the series detail (shown in the preview; the series apply has no series-notes column and never composes series notes into an issue's `<Notes>`) |

**`Publisher`**

| Field | Status |
|---|---|
| `name` | used → `publisher` |
| `api_url` | used → publisher id (cache key) |
| `country`, `year_began`, `year_ended`, `year_began_uncertain`, `year_ended_uncertain`, `year_overall_began`, `year_overall_ended`, `year_overall_began_uncertain`, `year_overall_ended_uncertain`, `notes`, `url`, `modified` | deliberately unused: Folio models a publisher as a name only (`publishers` table / `series.publisher`). There is no publisher-history, website or country field, and the 7-day name cache makes `modified` moot |
| `brand_count`, `indicia_publisher_count`, `series_count`, `issue_count` | deliberately unused: catalogue statistics with no Folio surface |

**`Story`** (inside `story_set` and `longest_story`)

| Field | Status |
|---|---|
| `type` | used → story selection: `comic story` for credits, characters, genres and synopsis; `cover` for `CoverArtist`. Text stories, ads and letters pages are ignored |
| `sequence_number` | used → story order |
| `page_count` | used → main-story pick (longest comic story, first on a tie) |
| `title` | used → `title` fallback (main story) |
| `script` / `pencils` / `inks` / `colors` / `letters` / `editing` | used → `Writer` / `Penciller` / `Inker` / `Colorist` / `Letterer` / `Editor` credits. Cover `pencils` and `inks` → `CoverArtist` |
| `characters` | used → `characters` + `teams` (first appearance, death) |
| `genre` | used → `genres` (title-cased, deduped) |
| `synopsis` | used → `description` (main story first, then other comic stories) |
| `keywords` | used → `tags` |
| `feature` | deliberately unused: the closest slot is ComicInfo `MainCharacterOrTeam`, which `GenericMetadata` doesn't model (it is carried through from `comic_info_raw`). Possible follow-up via the add-a-field recipe |
| `first_line` | deliberately unused: the opening line of dialogue is not a summary, and there is no slot for it |
| `job_number` | deliberately unused: a publisher-internal production code |
| `notes` | deliberately unused: per-story indexer notes. The issue's `notes` are already mapped, and stacking story notes would bloat `<Notes>` |

Tally: 11 paths (8 used, 3 unused). 93 fields across the six object
schemas (not counting the four pagination envelopes): 64 used, 29
deliberately unused. The unused fields are 16 `Publisher` catalogue
fields, 4 `Series` physical/locale fields, 4 `Story` fields, 2 `Issue`
indicia fields, 2 `IssueOnly` fields at search time, and the
overview's `on_sale_date` at search time.

Fixtures under `crates/server/tests/fixtures/gcd/` are recorded upstream
responses. Re-record with `curl 'https://www.comics.org/api/<route>?format=json'`
(anonymous is fine for a handful of calls at 30/h; keep to 1 req/s).

## Provider range detection ("Detect from providers")

Providers disagree on series boundaries. ComicVine lumps a run into one
volume; Metron and GCD split a legacy-renumbered relaunch into its own
series (GCD ends Fantastic Four (1961) at #416). The local series stays
whole and the exceptions live in `series_provider_range` (see CLAUDE.md,
"Provider series-boundary divergence"). Detection writes those rows.

**Entry points.** The detect endpoint
(`POST /api/series/{slug}/provider-ranges/detect`; the Details tab now
uses [coverage analysis](#provider-independent-coverage-analyze-coverage), admin, audited as
`admin.series.provider_range_detect`) runs
[`metadata/series_link.rs`](../../crates/server/src/metadata/series_link.rs)
for every provider. It no longer runs after a series apply: that hook
now queues a seeded coverage analysis (see
[Coverage after a series match](#coverage-after-a-series-match)), whose
result waits for the admin's Accept instead of writing ranges itself.
`auto_split::detect_and_map` remains as a library function (tests).

**Resolving the provider series.** Only providers that can list a
series' issues can show a split (`MetadataProvider::enumerates_series_issues`:
Metron, GCD). For each one, in order (Metron first, because its
cross-reference row also carries the GCD id):

1. **Linked**: a series `external_ids` row for that source (a `user` row
   wins), or the latest applied run candidate.
2. **Bridge, cache** (free): a cached series detail of a provider we're
   linked to that lists the target id, or a cached target series whose
   identifiers list one of ours (used only when exactly one matches).
3. **Bridge, network**: Metron's curated cross-reference
   (`GET /api/series/?cv_id=` or `?gcd_id=`, one request,
   `find_series_by_cross_ref`). For GCD, the linked Metron series'
   detail `gcd_id` (7-day cache). An ambiguous cross-reference (more than
   one row) is ignored.
4. **Search**: the provider's series search, `PreFilter::from_library`
   (blacklist + hard year gate), then `matcher::score_series`. A
   candidate is **strict** when it is at least MEDIUM, its sanitized name
   equals the local name, its start year equals the local year, its
   publisher doesn't conflict (unknown is fine: Metron's list and a cold
   GCD cache carry none) and it has no format mismatch. It is used only
   when it is the single strict candidate **and** its own issue list
   carries at least half of the local numbered issues
   (`MIN_CONFIRM_OVERLAP`; free for GCD because the search fills the
   index cache, and reused by the detector). Everything else that buckets
   MEDIUM or better comes back as `needs_confirmation` candidates (top 3)
   and is **never written**. The admin's "Use this series" writes a
   `user` external id through the normal external-ids endpoint and runs
   detection again.

Ids found by steps 2–4 are recorded with
`writers::set_external_id_promoting` and `SetBy::Provider(attestor)`
(`metron` for a Metron cross-reference, the provider itself for a search
hit). The writer keeps the user-precedence rule. If another live series
already owns that provider id, nothing is written and the source reports
`no_series` with a note.

**Detecting the split**
([`metadata/auto_split.rs`](../../crates/server/src/metadata/auto_split.rs)):

- Gaps are computed over the **numerically numbered** local issues in
  numeric order. Annuals, letter suffixes (`14AU`) and vulgar fractions
  are counted (`uncovered_specials`) but never put in a range: a range
  bound like `"Annual 1"` can't be matched by `range_map::issue_in_range`.
  Runs are cut at every covered local issue and at every number the
  matched series lists between two uncovered local issues, so a range
  never swallows an issue the main series carries. Duplicate numbers
  count once.
- Per run (at most `MAX_GAPS_RESOLVED` = 3 per provider per click): one
  broad issue search for the run's first issue, candidates restricted to
  that number, up to 4 detail probes for a missing series id, then the
  candidate series' own issue list must carry at least half of the run.
  A same-numbered issue of an unrelated series is not enough.
- Existing ranges are never overwritten. An overlapping run is
  `already_mapped`. An automated range whose issues the matched series
  now lists itself (or that points at the matched series) is reported in
  `stale_ranges`; the detector never deletes it — accepting that
  provider's coverage does (below).
- A rate-limit or credentials failure stops that provider (`rate_limited`
  / `error`); rows written before it stay written and are listed. Other
  providers carry on.
- When two or more providers were scanned, `agreement` says whether they
  found the same uncovered runs. Disagreement is normal: each provider
  routes its own issues through its own rows.

**Cost per click** (cold caches): Metron 1 cross-reference + ⌈n/100⌉
enumeration pages + per run (1 search + ≤ 4 probes + 1 enumeration);
GCD 0 requests when bridged, else 1–4 search pages; enumeration 0–1;
per run 1–2 searches + 1 series. A click stops starting new providers
after `DETECT_TIME_BUDGET` (40 s) so it stays inside the 60 s JSON route
timeout.

**Where the rows are used.** Issue search narrowing and the year gate
(`orchestrator::run_issue_search`), the sidecar apply's series-identity
overlay (`apply_series_via_sidecar`), the coverage card
(`/provider-coverage`), the issue page's alternate-series list
(`api/issues.rs`), the folder-name health check
(`scanner/folder_checks.rs`), the relationship engine (the `split`
continuation qualifier — only when a range links the pair — and the
`provider_range` → `see_also` source), and the Related tab's reading
order (a range shows as a sub-step of its series' node; see
`series-relationships.md`).

## Provider-independent coverage ("Analyze coverage")

Detection above is anchored on one matched main series per provider and
only searches for the gaps it leaves. That fails when a folder-pinned
local series spans several provider series in similar proportions, or
when numbers alone mislead (#1–12 of a 1998 volume vs #1–12 of a 2018
one). Coverage analysis
([`metadata/coverage.rs`](../../crates/server/src/metadata/coverage.rs))
has no anchor and covers ComicVine too. The Details-tab card uses it,
and so does the post-apply hook (seeded with the applied series, below);
the detect endpoint stays for the API.

**Main run only.** The local issue set (`coverage::load_local`, and
`auto_split::load_local_issues` for the detect endpoint) leaves out every
issue the scanner tagged with a `special_type` — annuals, one-shots,
specials, collected editions, whether from ComicInfo `<Format>` or an
`Annuals/` / `Specials/` / `Oneshots/` subfolder. They are not part of
the series' run: `… Annual 001.cbz` parses to number `1`, and analyzing
it as the run's #1 either reports a phantom gap or proposes a range to a
provider series that happens to list a #1. The analysis response carries
them as `excluded_specials` so the card can say "not analyzed: 3
annuals". Annuals still match their own provider series through the
issue search's annual rewrite (WP-5.6); nothing is lost.

**Issue lists.** `MetadataProvider::list_series_issues(id, IssueListOpts)`
returns `ProviderSeriesIssues` — per distinct canonical number the
provider **issue id** and **cover date**, plus the series name / year when
the listing carries them. `lists_series_issues()` gates it (true for all
three; `enumerates_series_issues()` stays the split detector's gate and
is still false for ComicVine).

| provider | call | cost |
|---|---|---|
| ComicVine | `GET /issues/?filter=volume:<id>&field_list=id,issue_number,cover_date,store_date,volume&limit=100&offset=N` | ⌈n/100⌉ (page cap 20) |
| Metron | `GET /api/issue/?series_id=<id>&page_size=100&page=N` | ⌈n/100⌉ |
| GCD | series index (free after a search) + summary, then `/api/series/<id>/overview/` pages holding the local numbers (`date_hint`, ≤ `LIST_DATE_PAGE_CAP` = 4) | 0–2 + ≤ 4 |

`coverage::provider_issues(state, source, series_id)` is the public
cache-then-fetch entry point: Redis `metadata:issue_list:v2:<source>:<id>`,
24 h (`ISSUE_LIST_TTL_SECS`). Only complete listings are cached; a GCD
entry missing dates for newly hinted numbers is refreshed (GCD's own
overview cache makes that cheap). `coverage::provider_issue_for(list,
number, year, month)` picks the provider issue for a local issue (date
breaks a duplicate number). The coverage card also reads series names
from this cache (`cached_series_label`), so a GCD series found only via a
link shows its name instead of `#5555`.

**Candidates** (≤ `MAX_CANDIDATES` = 8 per provider), in order: series
`external_ids` (a `user` row first), the latest applied candidate,
existing `series_provider_range` targets, the free metadata-cache bridge,
Metron's `?cv_id=` / `?gcd_id=` cross-reference (run once before the
providers fan out; its row seeds the CV and GCD ids), then series searches
on the local name + up to 2 aliases with **no year filter**, through
`pre_filter_series` (`PreFilter::from_library` blacklist; hard year gate
against the *latest* local issue year) and `matcher::score_series`,
keeping sanitized-name similarity ≥ 0.85. A candidate is **strict** when
the name is equal, its start year equals the local series year **or the
earliest local cover year** (a "Fantastic Four" folder labelled 2001
whose #½ and #1 are cover-dated 1998 is the 1998 volume), the publisher
doesn't conflict and there's no format mismatch; a user link counts as
strict. The detector's strict search (`series_link::classify_search`)
applies the same year rule. After a first cover, up to
`MAX_GAP_SEARCHES` = 2 issue searches (first issue of each uncovered
run, longest run first) can add candidates.

**Issue numbers.** Listings and local issues are matched on
`matcher::issue_number_compare_key`: the canonical number with fractions
as decimals (ComicVine / Metron list FF #½ as `"½"`, the file says
`"0.5"`). Provider queries keep the canonical form, which keeps the
glyph. `canonical_issue_number` drops a trailing parenthesised legacy
number (`matcher::split_legacy_number`): GCD writes dual-numbered runs
as `"42 (471) [Direct Edition]"` / `"500 (71)"` (FF 1998 #42–70 = legacy
#471–499, #500–508 = vol. 3 #71–79). Before this, GCD 11218 seemed to
lack #42–70 and the detector mapped them to the 1961 volume, whose own
#42–70 are from 1965–67. Only `<number> (<number>)` is split; `"1 (of
4)"` passes through. The legacy alias isn't used for matching yet (a
local file numbered `471` would also need GCD's narrowed issue search and
the issue scorer to understand it). `tests/provider_coverage_fantastic_four.rs`
pins the whole run (173 issues) against recorded ComicVine, Metron and
GCD responses. GCD brackets the number its indexers assign to an issue
printed without one: Smash! (1966) is `"[163]"`…`"[257]"` once it went
unnumbered. `gcd::descriptor_number` reads a bracketed plain number as
the number (`"[163]"` → `"163"`, `"[163] [Variant]"` → `"163"`), so those
issues list and match like printed numbers; `"[nn]"` ("no number") and
other bracketed text stay as they are and never match.

**Assignment + cover** (`compute_cover`, pure): a local issue is eligible
for a candidate listing its canonical number with a non-conflicting date
(`date_match`: ±6 months with months on both sides, else year ±1; no date
⇒ number-only). Only the candidates at the issue's best date level stay
eligible. Greedy set cover then takes the candidate eligible for most
unassigned issues (ties: date-confirmed count, strict, name similarity,
origin, id). The largest coverer is the main (a user link, or the admin's
"Choose series", is forced first). Every other used series becomes ranges
via `auto_split::split_runs`, cut at every number the main lists and
every local issue assigned elsewhere or uncovered. Non-numeric issues
assigned to a non-main series are reported (`unranged_specials`), never
ranged.

**Confidence**: High = strict main and every assignment date-confirmed
(and no partial listing); Medium = one of them; Low = neither.
`auto_acceptable` = High + changes something + no conflict with
user-set data (a user link to another series, a user range overlapping a
proposed range or disagreeing with the proposal).

**Job + API** (`jobs/provider_coverage.rs`, `api/provider_coverage.rs`):

- `POST /api/series/{slug}/provider-coverage/analyze` `{auto_accept}` →
  `202 {job_id, state, queued}`; audited
  `admin.series.provider_coverage_analyze`. A series with a queued /
  running job (< 15 min old) gets that job back. Queue `provider_coverage`,
  concurrency 1.
- `GET /api/series/{slug}/provider-coverage/analysis` → state + the grid
  (`local_issues` × `providers[].cells`, candidates, proposed ranges with
  `new` / `already_mapped` / `conflict`, uncovered, stale ranges,
  conflicts, requests vs budget). The record (Redis `coverage:job:<id>`,
  `coverage:series:<series_id>`, 24 h) stores the candidates with their
  listings; the view is rebuilt from it + current rows on every read.
- `POST /api/series/{slug}/provider-coverage/accept`
  `{source, main_series_id?}` → `AcceptOutcome`; audited
  `admin.series.provider_coverage_accept` (`auto: true` when the job did
  it). Main id via `writers::set_external_id_promoting` — `SetBy::User`
  for an admin accept, `SetBy::Provider(source)` for auto-accept — and
  never over a `user` row (a chosen main contradicting the user's link
  refuses the whole accept). Ranges via `auto_split::insert_detected_range`
  (`cross_reference`); overlaps are skipped. A created or removed range
  enqueues relationship suggestions for the library.
- **Stale range cleanup (range hygiene).** Once the accepted proposal's
  main is the series' id for that provider (written now, already linked,
  or the user's own link), the accept **deletes** the provider's stale
  ranges — rows that point at the main series, whose issues the
  proposal files in another series, that no local issue falls inside
  any more (`EMPTY_RANGE_REASON`; a file moved, renumbered or removed —
  a `user` row with no issue inside is left alone, not even a conflict,
  since it may map issues the folder doesn't hold yet), or whose only
  issues look misfiled (`MISFILED_RANGE_REASON`, below) — but only rows whose `set_by` is an
  automatic source (`auto_split::is_automatic_range`: `cross_reference`,
  `auto`, `provider` or a provider name such as `metron` / `gcd`). A
  `user` row is never deleted (it shows as a conflict instead), and the
  delete repeats the `set_by <> 'user'` guard in SQL. The proposal is then
  rebuilt against the remaining rows, so a range that only conflicted
  with a deleted row is written by the same accept. The outcome lists
  them in `stale_ranges_removed` (`stale_ranges` keeps only the ones left
  because the main wasn't put in place); the accept's audit row carries
  each removal (`stale_ranges_removed`: id, provider series, bounds,
  former `set_by`, reason), for admin and automatic accepts alike. The
  coverage links resync after the delete — a deleted range's "not in your
  library" row goes with it — and the similarity cache is invalidated
  when that removes a row or promotes a pair. The card and the accept
  toast say what went: "Removed 1 stale range: GCD #42–70 → Fantastic
  Four (1961)" (the owner's FF (2001) case, pinned in
  `tests/provider_coverage_fantastic_four.rs`). Stale ranges alone count
  as a change (`has_changes`), so Accept stays enabled for them and a
  High-confidence automatic accept cleans them up too.

Every `fold_targets` consumer (issue search narrowing, the sidecar series
overlay, the coverage card, the issue page's alternate series, the
relationship engine) reads the written rows directly.

**Budgets** (`request_budget`): ComicVine 40, Metron 30 (one short
`QuotaExceeded` is waited out), GCD 30 (searches counted at 2 pages); an
analysis wall clock of 240 s. Typical cost for a two-volume folder, cold:
ComicVine 1 search + ⌈n/100⌉ per listed volume (Daredevil 1998 + 1964:
7); Metron 1 search + ⌈n/100⌉ per series (8); GCD 1–2 search pages + ≤ 4
overview pages per series (9). Warm (24 h): one search per provider.

**Reusing coverage for per-issue lookups.** After an accept, a local
issue's provider series is `range_map::fold_targets(...)`, and its
provider issue is `provider_issue_for(provider_issues(...), number,
year, month)` — no search needed, one detail fetch. Metadata batches do
exactly this (next section).

## "Match this series…" coverage hints

Each series candidate in the match dialog can show how well it covers
the local issues: "Covers 160 of your 173 issues · #600–611 aren't in
this series". **Display only** — the hint never feeds `Score`, the bucket,
`MatchOutcomeKind` or the candidate order, so the golden suite is
untouched.

- `GET /api/series/{slug}/metadata/coverage-hints?run_id=&ordinals=0,1,2`
  (series ACL, like the candidates poll) →
  `{hints: [{ordinal, source, external_id, status, reason?, local_total,
  covered, date_confirmed, date_conflicts, missing_count, missing_runs[],
  listed_count, partial, requests}], max_per_request}`.
- **Assignment** is `coverage::hint_from_list`: the candidate's issue list
  as a single `compute_cover` candidate (number via
  `issue_number_compare_key`, cover date via `date_match`). `missing_runs`
  are runs of consecutive *local* issues it doesn't cover (first 6);
  `date_conflicts` counts numbers it lists with a conflicting date.
- **Cost bounds.** At most `HINT_MAX_PER_REQUEST` = 3 ordinals per request
  (422 otherwise). The dialog asks for the top three once the run is
  `completed` (only CV / Metron / GCD candidates); any other candidate
  only on its "Check coverage" click (one request per click). Lists come
  through the shared 24 h issue-list cache (`provider_issues_with`), so a
  repeat — and the post-apply analysis or a batch direct lookup of the
  applied series — is free. Uncached lists draw on a per-series,
  per-provider hint budget equal to the coverage `request_budget` (CV 40,
  Metron 30, GCD 30) per `HINT_BUDGET_WINDOW_SECS` (1 h, Redis
  `metadata:coverage_hint:spent:v1:<series>:<source>`), with `max_pages`
  = what's left, and a `HINT_TIME_BUDGET` of 30 s per request (inside the
  60 s JSON timeout). A quota denial is not waited out. Typical cost per
  candidate, cold: ComicVine / Metron ⌈n/100⌉ pages, GCD index + ≤ 4
  overview pages.
- **Not computed** (`status: not_computed`, `reason`): `not_configured`,
  `not_listable`, `budget`, `rate_limited`, `time_budget`, `error`,
  `no_local_issues`. The dialog prints the reason.

## Coverage after a series match

A successful series apply queues a `provider_coverage` job **seeded**
with the provider series it applied
(`jobs::provider_coverage::enqueue_after_series_apply`, called from
`jobs/metadata_apply.rs::handle_series` after
`persist_applied_series_external_ids`, and from the compare view's
`composite_apply_series`). This replaced the M7 post-manual-apply
auto-split hook — one mechanism, and its result is presented for
confirmation instead of written.

- **Seeds** (`seeds_from_run`): the run's candidates with `applied_at`,
  newest per provider, with the applied `SeriesCandidate` so the seed's
  strict identity (name / start year / publisher / format) is known
  without a search. Only the seeded providers are analysed
  (`JobRecord.sources`).
- **Seeded analysis** (`analyze_provider`): the seed joins the known ids
  (forced main in `build_view`, after an explicit "Choose series" and a
  user-set link — user precedence holds; a different user link shows as
  a conflict). Known ids are listed first and the name searches are
  skipped; when they already cover every local issue nothing else runs,
  otherwise up to 2 gap issue searches find the series holding the rest.
  Fantastic Four seeded with Metron 1711: list 1711 (2 pages, usually
  cached by the dialog's hint) + 1 issue search for #600 + list 1713 →
  range #600–611 → 1713, High confidence. ≈ 1–3 requests per apply.
- **Accept**: nothing is written by default. The Details tab's
  `<CoverageAfterMatchPrompt>` ("This folder spans 2 Metron series —
  accept the ranges?") calls the usual `POST …/provider-coverage/accept`
  (no `main_series_id` → the seed stays main). The job auto-accepts only
  when `metadata.coverage_auto_accept` is on **and** the existing rule
  holds (High, changes something, no user conflict); an actor-less
  (scheduled) apply never auto-accepts.
- **Which applies** — `metadata.coverage_after_series_apply`:
  `off` | `manual_only` (default: the dialog's single-candidate and
  compare-view applies) | `all` (adds bulk "Apply" from a batch review,
  `ApplySeriesJob.bulk`, and automatic `SingleGoodMatch` applies,
  `is_auto`). Bulk / automatic enqueues are deduped per series (an active
  job is reused; a still-queued one absorbs the new seeds) and skipped
  while `MAX_QUEUED_AFTER_APPLY` (50) coverage jobs wait.
- `GET …/provider-coverage/analysis` carries `trigger`
  (`analyze` | `series_match` | `bulk_series_match`) and each provider's
  `seeded_series_id`.

`tests/match_series_coverage.rs` pins the hints (bounded, request counts,
cache, budget, ranking unchanged), the seeded job (request counts, no
write before Accept, auto-accept setting), the `off` / `manual_only` /
`all` behaviour with dedupe and the queue cap, and the settings chain.

## Batch direct lookups (series coverage)

Every metadata batch child — series page "Fetch metadata → All issues /
Only missing or partial", a grid selection, a saved view, and their
quota resumes — is a `SearchIssueJob` with `direct_lookup = true`
(`enqueue_issue_search` sets it whenever a `batch_id` is present; the
single-issue dialog search keeps `false` so the operator still sees
alternatives — it adds the coverage candidate next to the search instead,
`DirectMode::Additive`; see [Coverage tie-ins](#coverage-tie-ins)). For each enabled provider,
`orchestrator::run_issue_search_with` → `direct_issue_candidate`:

1. **Target**: the provider's `EffectiveTarget` from the job's
   `series_targets` (`range_map::resolve_for_issue` → `fold_targets`: a
   covering range row, else the series-level external id). An annual
   only uses a range target, as the search does.
2. **List**: `direct_lookup::resolve_issue_id` →
   `coverage::provider_issues_with` (Redis, 24 h; date hint = this number,
   so GCD reads only the overview page holding it) →
   `coverage::lookup_provider_issue(list, canonical, year, month)`.
3. **Detail**: `apply::fetch_issue_detail_cached` — the same
   `metadata_cache` issue row (24 h, conditional revalidation) the apply
   reads, so the later apply is free.
4. **Score**: `lookup::issue_candidate_from_detail` → the ordinary
   `score_issue_candidates` (cover pHash when the local issue has one)
   under the hard year gate (`declared_year` for a range), then the
   usual `finalize_ranking`. The bucket is the matcher's: nothing is
   forced to High, and the cover-Hamming ladder is untouched.
   `RankedCandidate.coverage` (→ `score_breakdown.coverage`:
   `{provider_series_id, via_range, date, reason}`) labels it "matched by
   series coverage (number + cover date)" in the dialog.

**Falls back to today's search** (narrowed, then broad) with a recorded
`FallbackReason` when: there's no target (`no_target`); the provider
can't list issues, the listing failed or came back page-capped and the
number isn't in it (`list_unavailable`); the number isn't listed
(`not_listed`); every same-numbered entry's cover date conflicts
(`date_conflict`, ±6 months / year ±1 as in coverage); the detail fetch
failed (`detail_unavailable`); or the matcher rejected it
(`rejected_by_matcher`: the hard year gate dropped it, or a cover
comparison landed LOW — a wrong mapping). A text-only LOW is kept: the
narrowed search would return the same issue with the same score. A
listing that fails (non-quota) or is page-capped is skipped for
`LIST_MISS_TTL_SECS` (1 h) so later issues of the batch don't re-request
it.

**Observability.** Each run stores `query.coverage_lookups =
[{source, path: direct|search, fallback?, provider_issue_id?}]`;
`GET /api/metadata/batch/{id}` tallies them into
`aggregate.lookups[] = {source, direct, search, fallbacks[{reason,
count}]}` (ComicVine, Metron, GCD order), shown under the Review tab's
batch header.

**Cost.** Per covered issue per provider: 0 searches + 1 detail fetch
(which the apply then reuses), instead of 1–2 searches + 1 detail at
apply; plus each provider series' issue list once per 24 h (ComicVine
⌈n/100⌉, Metron ⌈n/100⌉, GCD index + one overview page per 50 numbers).
`tests/metadata_batch_direct_lookup.rs` asserts 10 covered Fantastic
Four issues → 0 ComicVine / 0 Metron searches, 10 details each, lists
fetched once (CV 2 pages, Metron 3).

**Bucket.** With no local cover hash a correct direct candidate scores
on text alone — the FF fixture lands MEDIUM (67.5: the 2001 folder year
vs the 1998 volume), so it goes to "needs review" (bulk *Fill missing*),
not "Accept all strong". With a cover hash, a 0-bit match lands HIGH
through the ladder. Letting a date-confirmed coverage match raise MEDIUM
to HIGH is a proposal, not implemented.

**"Only missing or partial"** (`scope=incomplete`) also selects issues
whose description equals the series description (`series.summary` or a
cached provider series description matched to it), HTML-stripped,
whitespace-collapsed and case-folded, shared by ≥ 2 issues, and not
user-pinned (`field_provenance` `description`/`summary` `set_by =
'user'`) — `api::metadata_search::series_description_leaks`, the strict
query from `metadata-sidecar-writeback.md` § "Repairing issues a series
apply overwrote". They are selected whatever their completeness tier
(including *Accepted*).

## Guided "Refresh this series…"

Series page ⋯ → **Fetch metadata → Refresh this series…** (admins; the
coverage and Review surfaces are admin-only) walks the three actions in
order plus the review, in one stepper dialog
([`SeriesRefreshDialog.tsx`](../../web/components/library/SeriesRefreshDialog.tsx)).
It only drives existing endpoints; the individual menu actions stay.

1. **Series match** — the embedded `MetadataMatchForm` (`embedded`:
   no title / Close, the host's step panel is the single scroll region),
   coverage hints included. When the series already has series-level
   `external_ids` the step first lists them with **Keep current match**
   (no search is made) or **Search for a match**.
2. **Coverage** — after a match applied *in the flow*, waits (polling the
   status every 2 s) for the seeded job `enqueue_after_series_apply`
   queues, unless `metadata.coverage_after_series_apply` is `off`; it
   never starts a second, unseeded job while waiting ("Run it now" is
   there if the job never shows). Otherwise it reuses the latest job or
   offers **Analyze coverage** (`auto_accept: false`). Per provider:
   `promptHeadline`, new ranges, `requests of request_budget`,
   **Accept** (`POST …/provider-coverage/accept`, `main_series_id: null`)
   or **Skip** (client-side; nothing is written).
3. **Per-issue fetch** — *Only missing or partial* (default) or *All
   issues* → `POST …/metadata/batch[?scope=incomplete]`, with the
   estimate below; progress polls `GET /metadata/batch/{id}` (2 s).
4. **Review** — the batch's counts, `aggregate.lookups`
   (`BatchLookupSummary`), **Accept all strong** (`filter: all_strong`)
   and **Fill missing** (`all_needs_review` + `fill_missing`) via
   `POST /metadata/batch/{id}/apply`, and **Open in Review**
   (`/admin/metadata?tab=review&batch=`). *Replace all* stays on the
   Review page behind its confirm.

Nothing writes without a click; auto-accept stays the job's setting-gated
High-confidence rule, and writeback semantics are the endpoints' own.

**Resume** — `GET /api/series/{slug}/metadata/refresh-status`
([`api/series_refresh.rs`](../../crates/server/src/api/series_refresh.rs),
`RequireAdmin`, read-only, no provider call) aggregates server state, no
new table, inside a 24 h window (`RESUME_WINDOW_SECS` = the coverage
record TTL):

- `series_match`: `links` (series `external_ids` with `set_by`),
  `latest_run`, `applied_at` (newest `metadata_run_candidate.applied_at`
  of the series' runs);
- `coverage`: the latest `coverage:series:<id>` job (`state`, `trigger`,
  `requested_at`, analysed `sources`);
- `batch`: the latest `series_issues` batch whose children are this
  series' issues, with `unfinished` (children not `completed` / `failed`);
- `coverage_after_series_apply`, and `fetch_estimate` (below).

`resume_step`: a batch newer than the apply and the coverage job →
`fetch` while children are unfinished, else `review`; else an apply or a
coverage job → `coverage`; else `match`. The dialog pins that step on
open (later refetches don't move the user), marks earlier steps done, and
moves fetch → review by itself when the batch finishes. Closing and
reopening the dialog re-reads it.

**Fetch estimate** — per batch scope (`all`, `incomplete`, selected by
the shared `series_batch_issue_ids`, the same function
`create_series_batch` uses) and enabled coverage provider: `direct` =
issues with a `fold_targets` target (annuals only via a range) on a
provider that lists series issues, `search` = the rest. Shown as
"ComicVine: 170 direct · 3 searched (≈ 173–176 requests)": a direct
lookup is one detail request, a search 1–2, plus each provider series'
issue list once per 24 h. It is an upper bound on direct lookups — an
unlisted number or a date conflict still falls back to a search.

`tests/series_refresh_status.rs` pins the status (FF fixtures, no
provider request), `web/tests/library/series-refresh-dialog.test.tsx`
the stepper (happy path, keep current match, coverage accept / skip,
batch scope, Review handoff, resume after reopen).

## Coverage tie-ins

Four consumers of accepted coverage (series-level `external_ids` +
`series_provider_range`, folded by `range_map::fold_targets`) and the
24 h issue-list cache (`coverage::provider_issues*`).

### Compare mode uses coverage

`DirectLookupCtx.mode` (`direct_lookup::DirectMode`) says what a
provider's direct lookup does to its search: `Replace` (batches — a hit
skips the search, a miss searches), `Additive` (the match dialog — the
hit is added **and** the search runs) and `Only` (the issue-level
refresh — a miss is recorded, never searched). The dialog's issue search
(`api::metadata_search::search_issue`) pushes `SearchIssueJob {
coverage_candidates: true }` unless the user sent query overrides, so
each covered provider's run carries its coverage-assigned candidate
(`score_breakdown.coverage`, scored by the ordinary matcher; nothing is
forced and the golden suite is unchanged). The compare view's default
columns (`composite::default_best_per_provider`, and the dialog's
`defaultCompareOrdinals` in `web/lib/metadata/coverage-hint.ts`) take,
per provider, the coverage candidate when the run has one, else the
best-ranked candidate (today's search). `CompositeProviderColumn.via_coverage`
labels the column "From series coverage". Cost: one cached detail fetch
per covered provider per dialog search (the row the apply reads).

**Per-field default** (`merge::choose_field_candidate`, the compare
view's pre-selected radio per row — "most complete, then most
trusted"): a scalar takes any non-empty value (page count 0 is empty); a
junction takes the richest set, counted as *distinct* entries (names
case-insensitive; a credit is a name + canonical role pair, and a credit
with no role from the provider is not counted; equal credit pairs prefer
more distinct people). Every tie then breaks by the candidate's match
bucket — a `high` match over a `medium` one, since a weaker match is
likelier to be a different issue — before `provider_preference`
(`metadata.merge_provider_preference`, default Metron, ComicVine) and
finally the lower ordinal. The credits cell reads "13 credits (10
people)" so two equal counts can still be told apart. External ids are
unioned, never picked.

### Issue-level library / weekly refresh

`metadata::refresh::fan_out_issue_refresh` — called by
`POST /libraries/{slug}/metadata/refresh` (any scope; response
`issue_refresh: IssueRefreshOutcome`) and by the weekly cron after the
series scopes. Settings (registry + `Config` + `apply_overlay_row` +
admin Settings tab, `Config::validate` range 1–1000):

| key | default |
|---|---|
| `metadata.issue_refresh_enabled` | `false` — off ⇒ returns `enabled: false` without a query or a provider call |
| `metadata.issue_refresh_per_provider_cap` | `200` (`ISSUE_REFRESH_DEFAULT_CAP`) |

`select_issue_refresh` (pure DB reads): active issues with a number in
non-paused, non-removed series of the library whose series has a
series-level id or a range for a provider that lists series issues;
**stale only** (`last_metadata_sync_at` null or older than
`metadata.stale_after_days`), ordered **never-synced first, then oldest
sync**, then `created_at`; issues with an issue-scope run started in the
last `ISSUE_REFRESH_RECENT_RUN_DAYS` (7) are skipped. Each issue gets the
providers `fold_targets` gives it (an annual only via a range, as the
search) whose per-provider quota isn't spent; an issue with none left is
skipped. Pages of 500, at most 20,000 rows read.

The picks become one `metadata_batch` (`scope = 'issue_refresh'`,
`trigger_kind` = the refresh's — `bulk_action` / `weekly_refresh`) and
one `SearchIssueJob { direct_only: Some(sources) }` each
(`enqueue_issue_search_with`): the run lists only those providers and
uses `DirectMode::Only`. Results land in Review; because the children
are non-manual, `maybe_auto_apply_issue` (library
`metadata_auto_apply_strong_matches` + `SingleGoodMatch`) still applies
— the only path that writes without review. Pacing is the queue + the
providers' rate limiters. Per run ≤ cap detail requests per provider +
each provider series' list once per 24 h.

### Exact missing issues (provider manifest)

`metadata::issue_manifest` backs `GET /series/{slug}/collection`
(`CollectionReportView.manifest`, `expected_source`):

- **Segments** per coverage source (CV, Metron, GCD): the series-level id
  minus every number the source's ranges route elsewhere, plus each
  range's provider series **restricted to `[range_low, range_high]`**.
- **Lists**: `coverage::cached_provider_issues` — cache only (complete
  lists only are ever cached). A provider with an uncached segment is
  `loaded: false` and the manifest `note` says "<Provider> provider list
  not loaded — run Analyze coverage". The report request never calls a
  provider.
- **Agreement** (owner decision pending; recommended default): a
  number no local issue carries (`issue_number_compare_key`, so `½` ≡
  `0.5`) is **missing** when every provider with accepted coverage lists
  it; otherwise (some `not_listed`, or a provider `not_loaded`) it is
  **possibly missing** with each provider's `listing`.
- `used` (≥ 1 provider loaded) ⇒ `expected_source = "provider_manifest"`,
  `main_run.missing` / `possibly_missing` = the integral numbers,
  `trailing_missing = 0`. No coverage ⇒ `manifest: null`; nothing loaded
  ⇒ the interpolated `series_total` report plus the manifest (note).
  `total_expected` / `completeness_state` are unchanged (they mirror the
  saved-view predicate).

FF (folder 2001: #½, 1–70, 500–611, 605.1) with CV 6211 + Metron 1711 +
#600–611 → 1713 cached: nothing missing (was #71–499).

### "Not in your library" links from coverage ranges

`coverage::accept_provider` ends with `sync_coverage_links`: for each
provider series this source's ranges map to, the numbers its list
(cache first, else the analysis' listing — then only `listed_count`
minus owned is known) carries that no local issue does. If any, a
`relationships::external::record_coverage_links` row:
`set_by = 'provider'`, `evidence = {field: "coverage", ranges,
not_owned, note}`, confidence 0.7, kind `continued_by` when every extra
number is past the highest range bound, `continues` when all before the
lowest, else `see_also` (a cache-less listing is always `see_also`).
`SeriesExternalRelationshipView.note` ("Has #612–645") shows next to the
row. Rules:

- a target with **any** row of this series and source — Metron
  `associated`, user, or dismissed (any kind) — is skipped (no
  duplicate; dismissal memory; user > provider);
- `record_provider_links` (Metron `associated`) prunes only its own
  rows, and deletes a live coverage row whose target it now links;
- a live coverage row no longer backed (range gone, all owned) is
  deleted; a kind change replaces it;
- promotion (`promote_series_rows`) runs after, as for `associated`.

`AcceptOutcome.external_links` counts the rows written.

`tests/coverage_tie_ins.rs` pins all four (FF fixtures): coverage
candidates in the dialog run and the composite default, today's search
without coverage; the refresh off (no call) / on (200 per provider,
stale first, direct only, batch + trigger) / per-provider cap / settings
chain; the manifest (FF nothing missing, agreement vs possibly missing,
uncached ⇒ note and no fetch); the links (created, deduplicated against
`associated`, dismissal kept, none for a fully owned range series).

## Adding a new provider

1. Implement `MetadataProvider` in `metadata/<name>.rs`. Look at
   `metron.rs` as the cleaner reference (CV's envelope handling is
   noisier); `gcd.rs` is the template for an upstream whose schema is
   unstable (untyped `Value` + alias reads).
2. Add the provider's auth credentials to the settings registry
   (`crates/server/src/settings/registry.rs`) + Config struct +
   `apply_overlay_row` (mirrors the metron entries).
3. Add the `Source::<Name>` variant + `Source::as_str` + `Source::label`
   + `Source::from_str` aliases + `canonical_url` template.
4. Append to `build_providers` in `orchestrator.rs` (priority order
   is positional) and add the `Source` arm to `apply::build_provider`,
   `api/admin_metadata.rs` (`provider_views` + `test_provider`),
   `budget::for_provider`, and the CSP `img-src` allowlist for its
   cover host. Web: `ProviderConfigForm` + `ProvidersTab` docs link.
5. Add a wiremock-backed integration test under
   `crates/server/tests/metadata_<name>.rs` mirroring `metadata_apply.rs`.
6. The matcher + apply + diff + UI surfaces auto-work since they
   speak only `GenericMetadata` + `Source` + `Identifier`.

## Adding a new metadata field

1. Add the variant to `MetadataField` enum + `SCALAR_FIELDS` const +
   `key()` match + `from_str` parser
   (`crates/server/src/metadata/field.rs`). The
   `key_round_trip_for_every_variant` test catches forgotten arms.
2. Add to the appropriate `SeriesUpdates` / `IssueUpdates` struct in
   `apply.rs`.
3. Add a `decide_str` / `decide_i32` / `decide_scalar` call in
   `apply_series` or `apply_issue`.
4. Add a `push_scalar` call in `diff::compute_series_diff` or
   `compute_issue_diff` for the preview pane.
5. If junction-shaped (one entity → many people / characters / etc.),
   write the junction reconcile helper in `writers.rs`.

## Reviewer heuristics — common mistakes

- **Don't hand-write `serde_json::json!({"error": …})` envelopes for
  metadata errors.** Route everything through `api::error(status,
  code, message)`. The error codes already in use:
  `metadata.candidate_not_found`, `metadata.run_not_found`,
  `metadata.no_providers`, `metadata.invalid_scope`,
  `metadata.queue`, `metadata.provider`.

- **Adding a new field on the issue / series row?** Update the M0
  schema migration's CSV rebuild + the writer's
  `rebuild_issue_csv_cache` + every test seed. The CSV columns are
  denormalized read-cache; they MUST be rebuilt on junction writes
  or they drift.

- **Touching the matcher weights?** The `metadata.auto_apply_threshold`
  setting (default 80) is calibrated against the current weight
  table. Rebalancing weights without revisiting the threshold breaks
  HIGH-bucket semantics across every existing `metadata_run_candidate`
  row.

- **Provider responses can carry NULL for any field.** The matcher
  treats most NULL cases as half-credit so a sparse but correct
  candidate isn't unfairly penalized vs a complete but wrong one.
  Don't change that without measuring the effect on existing match
  bucketing.

- **The diff endpoint's `selected_fields` is the source of truth for
  per-field opt-in.** Apply's `should_apply` reads it BEFORE the
  user-precedence rule. Adding a new gating predicate goes there,
  not in the writers.

- **Phash bonus is bounded.** Don't promote it above 10 without
  re-calibrating the HIGH threshold — at 15+ a single perfect cover
  match can rescue a flagrantly wrong name match.

## Files

- [`crates/server/src/metadata/`](../../crates/server/src/metadata/) — the whole subsystem
- [`crates/server/src/api/metadata_search.rs`](../../crates/server/src/api/metadata_search.rs) — per-entity HTTP routes
- [`crates/server/src/api/admin_metadata.rs`](../../crates/server/src/api/admin_metadata.rs) — admin dashboard routes
- [`crates/server/src/jobs/metadata_search.rs`](../../crates/server/src/jobs/metadata_search.rs) + [`metadata_apply.rs`](../../crates/server/src/jobs/metadata_apply.rs) — apalis workers
- [`web/components/library/MetadataMatchDialog.tsx`](../../web/components/library/MetadataMatchDialog.tsx) — the dialog
- [`web/components/library/MetadataPreviewPane.tsx`](../../web/components/library/MetadataPreviewPane.tsx) — M5 diff view
- [`crates/server/src/api/series_refresh.rs`](../../crates/server/src/api/series_refresh.rs) + [`web/components/library/SeriesRefreshDialog.tsx`](../../web/components/library/SeriesRefreshDialog.tsx) — guided "Refresh this series…"
- [`web/components/admin/metadata/`](../../web/components/admin/metadata/) — admin tabs

[provider]: ../../crates/server/src/metadata/provider.rs
[source-fromstr]: ../../crates/server/src/metadata/identifier.rs
[build-providers]: ../../crates/server/src/metadata/orchestrator.rs

## Series identity edits (roadmap WP-2.3)

`PATCH /series/{slug}` accepts the identity fields — `name`, `year`,
`volume`, `publisher`, `imprint`, `age_rating`, `total_issues`,
`language_code` — alongside the older `status` / `summary` / direction
fields. Each touched field is written and pinned with a
`field_provenance` row (`set_by='user'`): `Title`, `YearBegan`, `Volume`,
`Publisher`, `Imprint`, `AgeRating`, `TotalIssues`, `LanguageCode`.

Three readers honour those pins:

- the provider apply (`should_apply` / `user_pinned`) skips pinned
  fields unless an admin forces the apply;
- the scanner's series reconcile (`reconcile_status::apply_reconciled_status`)
  leaves a pinned name / publisher / volume / issue count alone even when
  a `series.json` sidecar carries another value;
- the scanner's ingest already keeps issue-level pins.

Renaming never re-homes a folder: the scanner resolves a folder to its
series by `match_key`, then `folder_path` (identity.rs tiers 1–2), so the
name / year change only affects display and provider matching. The
`normalized_name` column is refreshed with the new name.

## Rescan precedence (roadmap WP-2.5, decision D4)

For a library **without** archive writeback the database is the record
and the archive is a source. On every rescan the scanner applies the same
attribution ladder the provenance writer already enforced — **user >
provider > file** — to the columns themselves:

- a scalar whose `field_provenance` row is `user` or a provider name is
  left alone (`process.rs` `protected()`); only file-tier or unattributed
  columns are refreshed from ComicInfo / MetronInfo;
- junction tables owned by a user edit or a provider apply (credits,
  characters, teams, locations, genres, tags) are skipped by the rollup
  (`metadata_rollup::replace_issue_metadata_skipping`), so the provider's
  person ids and ordinals survive and nothing churns on each scan;
- a file-tier external id (`set_by=comicinfo|metroninfo`) never replaces a
  provider-set row (`writers::put_external_id` → `KeptProviderValue`);
- `review` has no provenance slot and no provider writes it, so it stays
  file-owned.

Edit endpoints write their user pins in the same transaction as the row
update (`api/issues.rs::update_issue_with_user_pins`), so a pin can no
longer be lost while the edit lands.

Libraries **with** writeback are the inverse model: the archive is
canonical and the rescan re-ingests what the composer wrote. There the
provider tier protects a column only while the archive's XML does **not**
carry its value — the provenance row is newer than the issue's
`last_sidecar_rewrite_at`, or the issue was never sidecar-rewritten (a
DB-direct fallback for a refused CBR/CB7, or an apply from before the
library enabled writeback). User pins protect in both models. See
[metadata-sidecar-writeback.md](metadata-sidecar-writeback.md#rescan-ingest-of-provider-values).

## Coverage: split parts and per-issue ids (2026-10-13)

Metron and GCD file some minis as one-issue series per part ("52 /
World War III Part One: A Call to Arms" … "Part Four: United We
Stand", each numbered 1) where ComicVine has one volume with #1–4.
Three rules in `metadata::coverage` handle that shape:

1. **Known ids are listed before the name searches.** A linked or
   bridged candidate whose name scores under `NAME_FLOOR` against every
   local name contributes its base name (the name with a `Part N: …`
   suffix removed, `split_part_name`) to the series searches, up to
   `MAX_PROVIDER_NAME_SEARCHES`. Hits from such a search are judged
   against that base name, so the siblings pass the floor.
2. **Part remap.** A listed candidate whose name carries an ordinal
   (`Part` / `Book` / `Chapter` + number, roman numeral or number word)
   and whose only listed number is 1 is re-keyed to the ordinal
   (`apply_part_remap`, `Candidate.part`). Local #4 is then covered by
   Part Four, never by Part Four's "#1". The cover makes one part the
   main and the others one-issue ranges.
3. **Accept writes issue ids.** Every cell with a provider issue id is
   written to `external_ids` (`entity_type = issue`, `set_by =
   cross_reference`, user rows kept, one id per local number) for every
   provider, ComicVine included. `AcceptOutcome.issue_ids_written /
   issue_ids_skipped` report it. This is what an apply or refresh uses
   for a part: a range maps the number, but the provider's number is 1.

Regression: `crates/server/tests/provider_coverage.rs::one_issue_parts_are_found_by_the_providers_name_and_linked_per_issue`.

**Undated local issues.** When a file carries no cover date, number-only
matching would let any provider series that lists the number claim it.
`load_local` gives such an issue a `fallback_year` (`set_fallback_years`:
the earliest of the folder year and the cover years of the dated issues
numbered *below* it) and `LocalCovIssue::date_match` treats a provider
cover date more than `FALLBACK_YEAR_SLACK` (3) years before it as a
conflict. The floor never confirms a match, so the proposal still reads
"matched by number only". Only lower-numbered issues bound it: Daredevil
(1964) is tagged from #145 (1977) only, and when the floor was the
earliest dated issue of the whole folder, every undated #1–144 refused
the real 1964–1976 dates and the 1998 volume claimed them by number
(2026-11-29). Regressions:
`provider_coverage::undated_folder_is_not_claimed_by_a_series_decades_earlier`,
`provider_coverage::untagged_early_issues_keep_the_folders_own_volume`.

**Number-only guards (2026-11-29).** Two prod accepts rested on issue
numbers alone (Daredevil (1964) #1–106 → the 1998 volume; a misfiled
`Giant-Size Hulk 01` in the undated Incredible Hulk (1968) #102–474
folder ranged onto three unrelated series). `build_view` now:

- flags a proposed range whose every issue is `DateMatch::Unknown` as
  `ProposedRange.number_only` and adds a confidence reason; a `new`
  number-only range keeps `auto_acceptable` false (High confidence
  already implies none, the guard is explicit), and the card warns
  under the provider before Accept;
- lists a lone far-off issue as `suspected_misfiled` instead of a range
  (`suspected_misfiled_ranges`): a number-only range of at most
  `MISFILED_MAX_ISSUES` (2) issues, at least `MISFILED_MIN_GAP` (25)
  numbers from every other numeric local issue, with at least
  `MISFILED_MIN_RUN` (5) of those. Its cell is blanked, so Accept writes
  neither a range nor a per-issue id for it, and any suspect blocks
  auto-accept. A date on either side is evidence, so dated split parts
  and adjacent relaunch ranges (52 / WW III, Fantastic Four #600–611)
  stay ranges;
- reports an automatic range with no local issue inside, or holding only
  suspected misfiled issues, as stale (see Stale range cleanup).

Regressions: the `coverage::tests` number-only / misfiled / stale unit
tests and
`provider_coverage::misfiled_stray_and_empty_ranges_in_an_undated_folder`.

**Bridging from the linked Metron rows (2026-10-14).** The Metron
cross-reference lookup (`?cv_id=` / `?gcd_id=`) only runs while no
Metron id is known, so once Metron was accepted on 52/WW III nothing
read its `gcd_id` any more and GCD came back `no_candidates`.
`analyze_sources` now also bridges the other way: for every wanted
provider with no id of its own it reads the linked Metron rows — the
main, then each `series_provider_range` in number order, at most
`MAX_METRON_ROW_BRIDGES` (4) — through the metadata cache
(`cache::get_or_revalidate`, seven days) and takes their `cv_id` /
`gcd_id` as bridged candidates. A provider can now carry several
bridged ids (`analyze_provider` takes a `Vec`), so a four-part split
reaches GCD as four candidates before any GCD search; the cached rows
make the next analysis and `series_link::cache_bridge` free. Regression:
`provider_coverage::gcd_is_bridged_from_the_accepted_metron_rows`.

**Issue cross-reference for uncovered runs (2026-12-01).** Providers also
disagree on series *names*: ComicVine files The Incredible Hulk Annual
#1–20 as one volume, while Metron and GCD start "The Incredible Hulk
Annual" at #5 (1976) and file #1–4, published as "King-Size Special" /
"Special", under another name. No local-name search, alias or gap issue
search (all by the local name, behind `NAME_FLOOR`) reaches it. After
every provider ran, `cross_ref_uncovered` uses the issue as the link:
for each run Metron leaves uncovered (longest first, at most
`MAX_ISSUE_XREFS` = 3, one request each) the issue id ComicVine (else
GCD) lists for the run's first issue goes to Metron's
`/api/issue/?cv_id=` / `?gcd_id=` (`find_issue_series_by_cross_ref`),
which answers with the Metron series holding it. Then, for ComicVine and
GCD, the Metron series covering what they leave uncovered are read as
rows (cached, ≤ `MAX_METRON_ROW_BRIDGES`) and their `cv_id` / `gcd_id`
join as candidates. Everything found is a `Bridge` candidate, listed and
date-checked like any other, inside each provider's request budget.
Regression: `provider_coverage::uncovered_run_is_found_by_issue_cross_reference`.
