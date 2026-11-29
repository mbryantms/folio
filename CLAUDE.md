# Folio (comic reader) — Claude Code project notes

Self-hostable comic reader. Rust workspace (axum + sea-orm + apalis) backing a
Next.js 16 web app. Spec: [`docs/dev/comic-reader-spec.md`](docs/dev/comic-reader-spec.md).

## Stack pins

- **Rust**: edition 2024, axum, sea-orm, apalis (Redis-backed jobs), utoipa for
  OpenAPI emission. Postgres 19 in dev (matches CI/test; versions before 17 break the search migration).
- **Web**: Next.js 16, React 19.2, Tailwind v4, TanStack Query v5, shadcn/ui
  (copy-in style under `web/components/ui/`).
- **Dev services**: Postgres 5432, Redis 6380, Dex 5556 — `just dev-services-up`.

## Dev workflow

```sh
just dev-services-up   # start postgres + redis + dex
just dev               # cargo run server + pnpm dev web in parallel
just openapi           # regenerate web/lib/api/openapi.json from utoipa
just test              # cargo test --workspace + pnpm test
```

**Browser entry point: `http://localhost:8080`** (the Rust binary).
The Rust server reverse-proxies HTML / `/_next/*` / static-asset
requests to the Next dev server at `http://localhost:3000` via the
upstream-fallback wired in M2 of the rust-public-origin plan. Hitting
`:3000` directly works for raw Next dev (useful when debugging the
client bundle) but bypasses the Rust middleware stack — auth, CSRF,
security headers — so it's not what `just dev` is set up for.

Web dev defaults to **webpack** (`next dev --webpack`), not turbopack. Turbopack
has an open dev-server leak — `RangeError: Map maximum size exceeded` from
`hot-reloader-turbopack.js` after extended sessions — that kills the dev process.
`pnpm dev:turbo` is available for the faster HMR if you don't mind restarting.

Default admin (first registered user becomes admin):
`first@example.com` / `correctly-horse-battery-staple`.

## Tooling pipeline

- **Rust**: `cargo fmt` (config in [rustfmt.toml](rustfmt.toml)) and
  `cargo clippy --workspace --all-targets -- -D warnings` (config in
  [clippy.toml](clippy.toml) + `[workspace.lints]` in [Cargo.toml](Cargo.toml)).
  All crates inherit lints via `[lints] workspace = true`.
- **Web**: `pnpm --filter web run lint` (ESLint flat config at
  [web/eslint.config.mjs](web/eslint.config.mjs)),
  `pnpm --filter web run format` (Prettier with
  [web/.prettierrc.json](web/.prettierrc.json) + `prettier-plugin-tailwindcss`),
  `pnpm --filter web run typecheck` (`tsc --noEmit`, strict mode).
- **Editor**: [.editorconfig](.editorconfig) enforces LF / no-trailing-WS / 2-space
  default (4 for Rust). VSCode workspace config in [.vscode/](.vscode/) wires
  format-on-save, ESLint code-actions, debug profiles for the server + integration
  tests, and a `check all` build task that fans out to all the above in parallel.

## MCP servers (registered in user-level Claude config)

- **context7** — pull current library/framework docs. Use whenever the task
  involves an external API surface (Next.js, React, sea-orm, axum, Tailwind,
  TanStack Query, etc.) before relying on training data.
- **playwright** — headless Chromium via `@playwright/mcp`. Use to drive the web
  app for UI verification, capture console/network during a flow, and produce
  screenshots. Snapshots dump to `.playwright-mcp/` (gitignored).
- **postgres** — read/write SQL against the dev database. Use for schema
  inspection, ad-hoc queries to verify migration outcomes, and EXPLAIN/index
  analysis. Connection string is the COMIC_DATABASE_URL env var.
- **Outline** — self-hosted Outline at `outline.example.com`. Use only when the
  user references docs/wiki content there.
- **Gmail / Google Calendar / Google Drive** — registered but unauthenticated;
  ignore unless the user explicitly asks.

## Tests

- Server integration tests share **one Postgres AND one Redis per process**
  (a migrated `comic_template` cloned per test via `CREATE DATABASE … TEMPLATE`,
  dropped in `TestApp::Drop`; Redis isolates each test onto its own **logical
  DB** — `redis://…/<n>` — `FLUSHDB`-ed on acquire). Run a single file with
  `cargo test -p server --test <name>` to iterate — plain `cargo test` boots a
  per-process Postgres + Redis testcontainer (no external services needed).
  - **Fast path: `just test-rust-fast`** runs the whole suite via
    `cargo-nextest` against throwaway external Postgres + Redis
    (`COMIC_TEST_PG_URL` / `COMIC_REDIS_URL`), scheduling every binary's tests
    in one global pool. CI uses the same (nextest + the Postgres & Redis service
    containers), split into 4 shards (`--partition count:N/4`, job
    `Rust — test (N/4)`, per-shard junit artifact `nextest-junit-shard-N`);
    see
    [`crates/server/tests/common/mod.rs`](crates/server/tests/common/mod.rs)
    and [`.config/nextest.toml`](.config/nextest.toml).
  - **Password hashing in tests:** `TestApp` sets
    `Config::password_hash_cost = HashCost::TEST` (argon2 8 MiB / t=1)
    because the suite registers hundreds of users. Production cost is
    `#[serde(skip)]` (never env-settable) and pinned by unit tests in
    `auth::password`; never lower it outside the harness.
  - **Redis logical-DB isolation (CI-speed Phase 3):** under nextest
    (process-per-test on a shared external Redis) each test's DB index is
    `NEXTEST_TEST_GLOBAL_SLOT`, so `[profile.ci] test-threads` must stay `≤` the
    Redis `databases` count (16 on the service container → 12). Plain
    `cargo test` (one process per binary) uses an in-process index pool instead.
  - The harness drops each clone DB on teardown so databases/connections stay
    flat on the shared server — do not remove `TestApp::Drop` or a big test file
    will exhaust `max_connections`.
- **Archive fixtures need real image signatures.** Every reader
  (CBZ/CBT/CBR) content-sniffs page candidates at open
  ([`archive::image_sniff`](crates/archive/src/image_sniff.rs)) and
  drops image-named entries whose bytes carry no image magic (reported
  as `SkippedArchiveEntries`). A test that writes `b"x"` under
  `page-001.png` gets a zero-page archive; prefix the PNG 8-byte
  signature (`\x89PNG\r\n\x1a\n`) or JPEG `FF D8 FF` instead. A
  "corrupt page" fixture (deep-validate `UnreadablePage`) is a real
  signature followed by garbage.
- Web tests: vitest under `web/tests/`. Default environment is node
  (static-markup / pure-function tests). Tests that need a real DOM opt in
  with `// @vitest-environment jsdom` as the first line and use
  `@testing-library/react` (`web/tests/dom/*` is the template;
  `web/tests/setup.ts` stubs ResizeObserver/matchMedia/pointer capture).
  Tests that touch routing/auth mock `next/navigation` and
  `@/lib/api/fetch`; see
  [web/tests/admin/layout.test.tsx](web/tests/admin/layout.test.tsx).
- Playwright runs in CI inside the `docker-smoke` job against the booted
  production images via the Rust origin (`PLAYWRIGHT_BASE_URL=http://localhost:8080`).
  Locally: `just docker-build && just docker-e2e` (set `SMOKE_APP_PORT=18080`
  while `just dev` holds :8080). `compose.test.yml` has its own compose
  project name (`folio-smoke`) so it never recreates the dev services.
  Specs use unprefixed URLs (`/sign-in`, not `/en/sign-in`).
  **Only the `setup` project registers** ([`admin.setup.ts`](web/tests/e2e/admin.setup.ts):
  first-user admin + library + scan, saved as a shared `storageState`);
  specs that need the admin go in the `chromium-admin` project (match list
  in [`playwright.config.ts`](web/playwright.config.ts)), which depends on
  `setup` — never register a user from a spec, or it races for the
  first-user admin role. Fixture series come from
  `web/tests/e2e/fixtures/make-library.mjs` (bump `FIXTURE_SERIES` in
  `support/admin.ts` when adding one).
  **a11y gates:** [`a11y.spec.ts`](web/tests/e2e/a11y.spec.ts) runs axe
  (WCAG 2.2 AA tags, `support/axe.ts`) over every HTML route at desktop
  and phone width — a new page is one line in its `ROUTES` table; a
  violation that needs a design decision is excluded per route (an
  `exclude` selector or `disableRules`) with the finding named, never by
  loosening the tags.
  `eslint-plugin-jsx-a11y` (`recommended`) is the static half; its
  configured rules carry their justification in `eslint.config.mjs`.
- CBR tests run against the committed `fixtures/synthetic-3page.cbr`
  (RAR5, stored entries, written by `fixtures/make-cbr-fixture.py`; its
  `--damaged-tail` / `--damaged-page` / `--damaged-page-head` flags write
  the damaged variants beside it);
  drop any real `.cbr` under `fixtures/` to exercise compressed archives.

## Conventions to preserve

- **Routing precedence (rust-public-origin v0.2)**: every request hits
  the Rust router first. The router is split into two groups in
  [`app.rs::router()`](crates/server/src/app.rs):
  - `bare` routes — what external clients hit directly without a
    prefix: `/health*`, `/auth/*`, OIDC callbacks, `/opds/*`, page
    bytes (`/issues/{id}/pages/{n}` and `…/thumb`), `/ws/*` upgrade
    endpoints, plus the `auth::local` form-action POSTs the Next
    sign-in form submits to.
  - `api` routes — every JSON endpoint the web app reaches via
    `apiFetch` (which prepends `/api/`). Mounted as
    `Router::nest("/api", api)`. The `/api/` prefix is back as of
    v0.2.1 because many JSON endpoints share path shapes with Next
    pages (`/admin/users`, `/series/{slug}`, `/audit`, …) and would
    otherwise collide with HTML routes. The `api` group alone is
    wrapped by `app::with_json_layers` — `TimeoutLayer` (60 s,
    `JSON_ROUTE_TIMEOUT`, 408 on overrun) + `CompressionLayer`
    (gzip/zstd, skips `image/*` and <32-byte bodies). `bare` is
    deliberately unwrapped so page-byte / thumbnail / OPDS-PSE /
    archive-download streams and `/ws/*` upgrades are never timed
    out or re-encoded; regression guards in
    `crates/server/tests/http_layers.rs`.
    **Long-body uploads are the one exception inside `/api`:**
    `POST /api/uploads` (32 MiB page images) is nested from a separate
    `long_body` group wrapped by `app::with_long_body_layers`
    (`UPLOAD_ROUTE_TIMEOUT` 10 min whole-request,
    `UPLOAD_BODY_IDLE_TIMEOUT` 60 s per body frame, no compression),
    because the timeout covers receiving the body and a big page over
    a phone link outlasts 60 s; add a route there (via the module's
    `upload_routes()`) only when its body can legitimately take that
    long and the handler does little beyond receiving it (the CBL
    import stays in `api`: small files, inline DB matching).
    **Body limits are explicit:** every group carries
    `DefaultBodyLimit::max(app::DEFAULT_BODY_LIMIT)` (2 MiB, 413
    `too_large` envelope); a multipart route that needs more raises it
    on its own sub-router (`/uploads` 32 MiB, `/me/cbl-lists/upload`
    4 MiB), the fallback proxy caps at
    `upstream::MAX_PROXY_BODY_BYTES` (64 MiB) and `/ws/scan-events`
    at 64 KiB messages; guards in `crates/server/tests/body_limits.rs`.
  - Anything no explicit route claimed falls through
    `Router::fallback(crate::upstream::proxy)`, which streams the
    request to the Next.js SSR upstream at `cfg.web_upstream_url`
    (env: `COMIC_WEB_UPSTREAM_URL`, default `http://localhost:3000`).
    The fallback is wrapped by the same middleware stack as every
    other route — `set_context` / `security_headers` / CSRF /
    TraceLayer all run on proxied requests. WebSocket upgrades for
    fallback paths get raw byte-level passthrough; `/ws/*` is still
    owned by explicit Rust handlers.

  **Adding a new route, decide first which group it lives in.**
  External-client/browser-form/streaming-bytes surface → `bare`.
  Web-app JSON the browser fetches via `apiFetch` → `api`. If both,
  register the same `routes()` in both routers (`auth::local::routes()`
  already does this for the dual form-action + cookie-API split). Do
  not re-introduce per-prefix rewrites or matcher exclusions in
  `web/next.config.ts` / `web/proxy.ts` — those v0.1.15-17
  workarounds were retired by the migration. See
  [crates/server/src/upstream/mod.rs](crates/server/src/upstream/mod.rs)
  and the plan at `~/.claude/plans/rust-public-origin-1.0.md`.
- **Error envelope** (audit-remediation M3): every server error is
  `{"error": {"code": "...", "message": "...", "details"?: ...}}`. The
  **only** construction site is
  [`api::error(status, code, message)`](crates/server/src/api/mod.rs)
  in `crates/server/src/api/mod.rs`. Every handler returns errors
  through that helper (directly or via a per-module thin alias that
  delegates). The shape is also reachable as `shared::error::ApiError`
  for handlers that need to attach additional response headers (e.g.
  `Content-Range` on 416 responses). Do not hand-build
  `serde_json::json!({"error": {...}})` at call sites — the lint
  surface in `M10` greps for that anti-pattern. The 9-variant
  `shared::error::ApiErrorCode` enum (~40 variants as of M0) is the
  long-term replacement for the stringly-typed `code` arg; M3's
  `api::respond(status, ApiErrorCode, msg)` is the typed entrypoint
  for new code.
  - **Field-level details (1.3)**: validation (422) responses carry
    `error.details` as a `[{field, message}]` list
    (`shared::error::FieldError`) so a client form can bind each
    message to its input. The single construction site is
    [`api::respond_with_field_errors`](crates/server/src/api/mod.rs),
    which `Validated<T>` and any handler running garde manually
    (`extractors::from_garde`) route through — don't populate
    `details` by hand for validation. The human `message` stays a
    complete summary so non-form callers lose nothing; empty field
    lists leave `details` unset (wire shape identical to a plain
    error). Web side: `apiMutate` parses it onto
    `ApiMutationError.fields`, and
    [`applyServerErrors(setError, err)`](web/lib/api/form-errors.ts)
    binds them onto a react-hook-form instance (adopted by the long
    admin forms in chunk 2.8).
- **Admin guard** (audit-remediation M1 + M2): admin-only handlers take
  `RequireAdmin` (or `RequireAdmin(actor)` when the handler also needs
  the actor id for audit-logging). The extractor lives at
  [`crates/server/src/auth/extractor.rs`](crates/server/src/auth/extractor.rs)
  and returns 403 + canonical envelope before the handler body runs —
  the gate is structural, not body-level.
  - **Account state** (E15): every credential path (cookie, Bearer JWT,
    app-password Bearer/Basic, OIDC callback, `/ws/*`) admits only
    `state = active` via `extractor::admit_state` — `disabled` → 403
    `auth.disabled`, `pending_verification` → 403 `auth.email_unverified`
    (`/auth/refresh` refuses non-active with 401 `auth.invalid`). So
    `CurrentUser` and `RequireAdmin` both refuse a pending admin; pending users
    never hold sessions, and the verify/resend/reset routes don't take `CurrentUser`.
  - **Inline `if user.role == UserRole::Admin` is reserved for ACL widening**
    (admin gets broader visibility on a handler users can also call):
    e.g. `series::get_one` lets admins open a soft-deleted series (readers
    get 404), `libraries::list` shows admins all libraries instead of just
    their ACL-grant set. Soft-deleted series are hidden from **every list
    surface for every role** (`access::active_series`, applied in
    `series::list`, the saved-view compiler and the OPDS catalogs); the
    admin Removed tab is the only place they appear.
    These handlers take `CurrentUser` and branch on role
    (`user.role` is the typed `entity::user::UserRole`, never a string;
    the AR-7 template for typed discriminator columns is in
    [`docs/dev/schema-restructure.md`](docs/dev/schema-restructure.md)). Confirmed
    legitimate sites (do not migrate to `RequireAdmin`): libraries.rs,
    ratings.rs, reading_sessions.rs, reading_log.rs, progress.rs,
    series.rs, issues.rs, page_bytes.rs, thumbnails.rs, issue_ocr.rs,
    opds.rs, library/access.rs.
  - **Mutating admin handlers** also call
    [`record_admin_action!`](crates/server/src/audit.rs) (or
    `crate::audit::record`) to write an `audit_log` row. The M10 CI tool
    will statically verify every `RequireAdmin` handler that returns
    success emits one; M2 added the regression guard in
    `crates/server/tests/audit_log_completeness.rs`.
- **Runtime config split**: infrastructure stays in `.env`; policy
  (SMTP, OIDC, auth mode, JWT TTLs, log level, workers) lives in the
  `app_setting` table and is editable via `/admin/{auth,email,server}`.
  DB wins over env (D1 in the plan). Secret rows are sealed with
  XChaCha20-Poly1305 under `secrets/settings-encryption.key`. See
  [docs/dev/runtime-configuration.md](docs/dev/runtime-configuration.md)
  for the slice-by-slice matrix and the "add a new setting" recipe.
- **Audit log**: every mutating admin handler emits via `crate::audit::record`.
  Action names are dotted (`admin.user.update`, `admin.user.library_access.set`).
  Append-only at the role level — never UPDATE/DELETE from a handler. The
  **one sanctioned deleter** is the scheduled export-and-trim job
  [`jobs/audit_log_retention.rs`](crates/server/src/jobs/audit_log_retention.rs)
  (daily 03:45 UTC, `audit_log.retention_days`, default `0` = keep forever,
  floor 90): it writes rows older than the cutoff to NDJSON under
  `data_path/audit-log-exports/` and deletes only what the file holds. Don't
  add a second delete path, and don't turn the job into a handler.
- **CSRF**: cookie-bound. POST/PATCH/DELETE require `X-CSRF-Token` header
  matching `__Host-comic_csrf` cookie. Bearer-auth requests bypass.
- **Cursor pagination**: `next_cursor` is opaque (base64). Don't expose ordering
  details to callers.
- **API types are codegen-driven** (audit-remediation M1+M1a+M1b+M1c
  complete, 2026-05-23). `web/lib/api/openapi.json` and
  `web/lib/api/types.generated.ts` are regenerated by `just openapi`
  from `#[utoipa::path]` annotations + `#[derive(ToSchema)]`. Both are
  `.gitattributes`-marked `linguist-generated`. `just openapi-check` is
  the CI drift gate; it regenerates both files into temp paths and
  fails when either disagrees with the checked-in copy.
  `web/lib/api/types.ts` is a **hybrid alias shim** (~370 lines):
  177 named types alias one-line over `components["schemas"]["X"]`;
  ~40 stay inline (frontend-only computed types, WS payloads, or
  typed enums where the Rust source still uses bare `String`). Each
  inline entry is a tracked debt; promote to alias once the Rust
  source derives `ToSchema` on the underlying enum (template:
  [`crates/server/src/auth/preferences.rs`](crates/server/src/auth/preferences.rs)).
  `web/scripts/build-types-shim.py` regenerates the partition.
  **Adding a new API type:** write the Rust `#[derive(ToSchema)]`
  struct + reference it in a `#[utoipa::path]` response/body, run
  `just openapi`, then add an alias to `types.ts` or rerun the shim
  script. Never edit the codegen files by hand; the drift gate will
  revert the change.
- **Notifications**: every mutation flows through `useApiMutation` in
  [web/lib/api/mutations.ts](web/lib/api/mutations.ts), which always
  toasts on error (unwrapping the server's `error.message`) and toasts
  on success when the hook author opts in via `successMessage`. Don't
  layer `toast.success(...)` at the call site — put the message on the
  hook. Variants: `toast.success` = completion with after-state,
  `toast.error` = failure, `toast.message` = symmetric toggle,
  `toast.info` = app-state notice (plan limits, coming soon),
  `toast.loading` = work without other progress UI. Shared strings
  (e.g. `"Want to Read isn't ready yet…"`, `"Name is required"`) live
  in [web/lib/api/toast-strings.ts](web/lib/api/toast-strings.ts).
  Form-submit no-changes paths use `disabled={!isDirty}`, not a toast.
  Auth forms (sign-in / register / forgot / reset) intentionally use
  inline `<Banner>` + `<FormMessage>` instead of toasts — see
  [docs/dev/notifications-audit.md](docs/dev/notifications-audit.md)
  §F-6. Destructive mutations get an `AlertDialog` confirm at the call
  site; marker deletes are the exception and use Undo toast actions
  via [web/lib/markers/recreate.ts](web/lib/markers/recreate.ts)
  instead.
- **List pagination**: list views must never silently truncate.
  Use `useInfiniteQuery` with an IntersectionObserver sentinel
  (template:
  [`web/app/[locale]/(library)/series/[slug]/IssuesPanel.tsx`](web/app/[locale]/(library)/series/[slug]/IssuesPanel.tsx)).
  New collection endpoints accept `cursor + limit` and return
  `next_cursor`; the response includes `total` only on the first
  page so subsequent fetches stay cheap. Filter chips drive
  **server-side** query params (e.g. `?status=ambiguous,missing`),
  not client-side `.filter()` over a finite array — the moment a
  cap exists, an in-memory filter starts lying. Surfaces with
  drag-reorder (collections) auto-walk all pages before enabling
  the DnD sensors so the reorder mutation sees the full list.

  **Reviewer heuristic — reject PRs that:**
  - Add `useQuery<...>` on a response with a `next_cursor` field
    (that's an infinite query in disguise; use `useInfiniteQuery`).
  - Pass a hardcoded high `limit:` (200+) to a list-fetching hook —
    "high enough for now" is exactly how the CBL >500 bug shipped.
    If the endpoint is genuinely unbounded, use cursor pagination;
    if it's bounded by domain (`/me/sessions`), leave it `limit:`-less.
  - Add a `.filter(...)` over the data returned by a list-fetch hook
    where the filter could be a server query param. Filtering an
    already-truncated parent set silently drops data once the parent
    hits its cap. The CBL Resolution tab was the canonical case.

  See [`docs/dev plans`](../../../.claude/plans/list-pagination-completeness-1.0.md) for the full rationale; regression guards
  in `crates/server/tests/cbl_lists.rs::entries_endpoint_walks_past_old_500_cap`
  and `web/tests/api/cbl-entries-next-page.test.ts` anchor the
  invariant — keep those passing.

- **Metadata-provider writes** (metadata-providers-1.0): every
  write to provider-touched data (`external_ids`, junctions like
  `issue_credits` / `issue_characters` / etc., scalar fields with
  provenance tracking, covers) goes through the audited writer
  surface in [`crates/server/src/metadata/writers.rs`](crates/server/src/metadata/writers.rs)
  — never raw `INSERT INTO issue_credits` or
  `am.title = Set(...)` from a new metadata handler. The writers
  enforce the **user-precedence rule**: a row with
  `field_provenance.set_by='user'` (or `external_ids.set_by='user'`)
  is never silently overwritten by a non-user write. Bypassing the
  rule requires the explicit `override_user_edits` flag, which is
  admin-only and audited as `metadata_apply_force`.

  **Reviewer heuristic — reject PRs that:**
  - Add direct ActiveModel writes to `issue_credits`, `issue_characters`,
    `issue_teams`, `issue_locations`, `issue_arcs`, `issue_concepts`,
    `issue_objects`, `issue_universes`, `issue_genres`, `issue_tags`,
    `issue_reprints`, or any `series_*` junction. The
    `writers::set_issue_*` / `set_series_*` helpers are the only
    audited write surface; they also rebuild the CSV read-cache
    on the parent issue/series (see `docs/dev/schema-restructure.md`
    "denormalized read-cache" section).
  - Add `INSERT INTO external_ids` from a non-writers caller.
    Always `writers::set_external_id` so the precedence rule fires.
  - Iterate `MetadataField::iter()` without an `is_junction()` /
    `is_cover()` guard. The flat-column update path and the
    junction-reconcile path can't share a switch.
  - Read or write user pins anywhere but `field_provenance`
    (`fetch_field_provenance_map` / `fetch_user_pinned_fields` to read;
    `writers::write_issue_user_pins` / `clear_issue_user_pin` for issue
    column pins). The old per-issue JSON pin column was dropped in
    WP-3.7 (`docs/dev/schema-restructure.md`).
  - Add a scanner write that overwrites a column or junction whose
    `field_provenance` is user- or provider-set (WP-2.5: `protected()`
    in `scanner/process.rs`, the `skip` set on
    `metadata_rollup::replace_issue_metadata_skipping`). On rescan of a
    non-writeback library, file values refresh only file-tier columns.
    **Writeback exception (#970):** in a writeback library the archive is
    canonical, so a provider row protects a column only while it is
    *newer* than the issue's `last_sidecar_rewrite_at` (or the issue was
    never sidecar-rewritten). A provider value Folio itself wrote into
    the archive is therefore ingested by the post-rewrite rescan — that
    is the intended path, not a violation; the rewrite job stamps the
    apply's provider rows at the rewrite time
    (`writers::write_field_provenance_at`). User pins stay protected
    everywhere, and non-writeback libraries keep the rule unchanged.

  See [`docs/dev/metadata-providers.md`](docs/dev/metadata-providers.md)
  for the architecture, [`metadata-operator-guide.md`](docs/dev/metadata-operator-guide.md)
  for tunables, and [`schema-restructure.md`](docs/dev/schema-restructure.md)
  for the M0 column-to-table migration.

- **Metadata writeback** (metadata-sidecar-writeback-1.0): when a
  library has both `allow_archive_writeback = true` AND
  `metadata_writeback_enabled = true`, the apply path inverts: instead
  of writing DB rows directly, it composes ComicInfo + MetronInfo
  XML, rewrites both into the archive (atomic temp → fsync → rotate
  older `.bak.N` → hard-link original to `.bak` → rename over →
  fsync-parent; the target is never missing), and enqueues a scoped
  rescan so the scanner re-ingests the freshly-written XML. The archive
  becomes the canonical source; the DB is downstream cache. Legacy
  DB-direct path stays for libraries with either flag off, and for an
  archive the sidecar path refuses (`rewrite_sidecars::sidecar_refusal`:
  CBR / CB7 without `auto_convert_cbr_on_scan` / `auto_convert_cb7_on_scan`) — the refusal is
  surfaced in `ApplyOutcome.sidecar_skip_reasons` (dispatch lives in
  `apply_issue` / `apply_series` / `composite`). What a rewrite keeps
  is one policy for every writer, `archive::rewrite_policy`: only junk
  and the Folio-managed sidecars are dropped; `CoMet.xml` / `.txt` /
  `.json` and any other foreign entry stream through byte-for-byte.
  Manual edits follow the same rule (WP-2.10): the issue PATCH,
  bulk-metadata, series PATCH and external-id (`…/external-ids`
  add / unlink, issue and series) handlers call
  `metadata::manual_writeback` after their row + provenance transaction
  commits (issue and series PATCH both write row + `user` pins in ONE
  transaction; a pin failure rolls the edit back); it composes both
  sidecars from the DB (empty provider payload) and enqueues the same
  job with `post_apply = None`. Non-writeback libraries get
  `NotWriteback` and no file is touched.

  **When adding a new metadata field**, the changeset must touch:
  1. The Rust struct in `crates/parsers/src/comicinfo.rs` (and/or
     `metroninfo.rs`).
  2. The serializer's `write_*` block in the same file.
  3. The composer in
     [`crates/server/src/metadata/sidecar_compose.rs`](crates/server/src/metadata/sidecar_compose.rs)
     (`compose_comicinfo` + `compose_metroninfo`).
  4. The scanner ingest path —
     [`process.rs`](crates/server/src/library/scanner/process.rs)
     (read the parsed value, stamp the issue/series row) and, when the
     field has a junction, the rollup in
     [`metadata_rollup.rs`](crates/server/src/library/scanner/metadata_rollup.rs).

  **Not the apply job.** The apply path runs the composer + enqueues
  the rewrite; the scanner ingest is the single place where parsed XML
  values become DB rows. Adding a direct `writers::set_*` call inside
  `apply_issue_via_sidecar` / `apply_series_via_sidecar` for entity-row
  writes bypasses the rescan-as-source-of-truth invariant and breaks
  drift detection.

  **Reviewer heuristic — reject PRs that:**
  - Add a new `writers::set_*` call inside `apply_*_via_sidecar` for
    a scalar / junction the composer can already emit. The XML +
    scanner ingest is the canonical path; direct writers from the
    sidecar apply path are reserved for **metadata-only** rows the
    XML schemas don't carry (today: variant covers via
    `set_issue_variants`, the provider primary cover via
    `apply_cover`, reprints, per-field provenance via
    `write_field_provenance` over `SIDECAR_ISSUE_PROVENANCE_FIELDS`,
    and the `last_metadata_sync_at` stamp — the XML can't say
    "ComicVine set this on date X", so the apply *decides* it and hands
    the decisions to the rewrite job as `PostRewriteWrites`, which
    records them only after the rewrite succeeded (WP-2.6 f); a failed
    rewrite writes none of them. The scanner's file-tier provenance writes
    (`writers::write_file_field_provenance`, `ON CONFLICT … WHERE`
    guard) refresh `comicinfo`/`metroninfo`/`series_json` rows freely
    but never downgrade `user` or provider rows — attribution
    strength is **user > provider > file**).
  - Add a synth row to `library_health_issue` via the scanner. Drift
    surfacing is **synthesized per-request** in
    [`api/health_issues.rs::list`](crates/server/src/api/health_issues.rs) —
    not persisted, doesn't go through the `HealthCollector` lifecycle,
    doesn't have dismiss/resolve semantics.
  - Trigger an unscoped library scan from the apply path. Each
    `RewriteIssueSidecarsJob` enqueues a per-issue scoped rescan
    (`skip_rescan = false`); the series-scope apply overrides with
    `skip_rescan = true` and fires one series-scoped rescan after the
    fan-out completes. Library-wide rescans here would O(N²) the work.
  - Return `Ok(())` from a writeback job handler on a failure it did not
    resolve (audit N-M7). `rewrite_sidecars::handle` returns `Err` for
    transient faults (I/O, archive write, conversion, DB) so apalis
    applies `JOB_MAX_ATTEMPTS`, and marks the triggering run `failed` on
    the last attempt; only a `WritebackError::is_refusal()` (format gate,
    writeback off, issue gone) is `Ok`. A busy per-entity mutex — in the
    rewrite job, the page editor and `metadata_apply` — goes through
    `jobs::busy_requeue` (bounded self-requeue, then run failed + library
    event), never a bare `return Ok(())` with "the caller will retry".
    Guards: `crates/server/tests/writeback_job_retry.rs`.

  See [`docs/dev/metadata-sidecar-writeback.md`](docs/dev/metadata-sidecar-writeback.md)
  for the architecture, migration recipe, and risk matrix. The M7
  rollout gauge is `folio_metadata_writeback_libraries_remaining` —
  once it stays at zero, the follow-up cleanup PR drops the legacy
  DB-direct apply branch.

- **Junctions are the truth, CSV columns are derived — for every write
  path.** The scanner copies ComicInfo strings into the flat columns
  and derives the junctions, then `rollup_series_metadata` rebuilds the
  columns of the whole series from the junctions
  (`writers::rebuild_series_issue_csv_cache`), so a file-tagged issue
  ends up with the same normalized names a provider apply writes. The
  issue detail endpoint exposes the junction content as
  `IssueDetailView.credits` / `cast` / `genres` / `tag_list`; the web
  issue page renders those. **Reviewer heuristic:** reject a web change
  that splits `issue.writer` / `characters` / … client-side (use the
  lists), and a server change that reads a CSV column as the source
  for anything a junction table holds. The one CSV-column splitter is
  `metadata_rollup::split_csv` (semicolon-aware, strips tagger ids,
  reattaches generational suffixes such as `, Jr.`); the sidecar
  composer's private bare-comma copy in `sidecar_compose.rs` is a known
  violation that remediation WP A1 removes — don't add another. (The
  `split_csv` in `api/series.rs` splits query-param lists, not metadata.)

- **Cover-image perceptual hashes** (metadata-providers-1.0 M9):
  every new cover (provider-applied or scanner-extracted) gets
  `phash` + `dhash` + `ahash` computed at write time via
  [`crate::metadata::phash`](crates/server/src/metadata/phash.rs).
  Decode failures soft-fail (column stays NULL; backfill job picks
  it up later).

- **Matching engine** (matching-accuracy-1.0): the matcher inverts
  the pre-M4 weighted-bonus model — cover-pHash is now the
  **primary** bucket discriminant. [`Score::bucket`](crates/server/src/metadata/matcher.rs)
  consults `cover_hamming` first using ComicTagger's verbatim
  ladder (`STRONG_SCORE_THRESH=8`, `MIN_SCORE_THRESH=16`,
  `MIN_ALTERNATE_SCORE_THRESH=12` for variant-source matches,
  `MIN_SCORE_DISTANCE=4` for the gap-to-next-best guard). Text
  scoring is the fallback when no phash is available. Don't add a
  weighted `cover_phash` bonus back onto `total` — the M4 inversion
  is intentional and the golden regression suite at
  [`crates/server/tests/matching_accuracy_golden.rs`](crates/server/tests/matching_accuracy_golden.rs)
  enforces it.

  **Pre-filter** ([`orchestrator::pre_filter_series`](crates/server/src/metadata/orchestrator.rs))
  drops candidates BEFORE scoring on (a) hard year gate
  (`cand > local + 1`) and (b) per-library
  `metadata_publisher_blacklist`. Always build via
  `PreFilter::from_library(...)` so bad JSON shape soft-fails
  instead of panicking.

  **Text pipeline**:
  [`metadata::title_norm::sanitize_title`](crates/server/src/metadata/title_norm.rs)
  + [`metadata::ratcliff::three_pass_ratio`](crates/server/src/metadata/ratcliff.rs)
  mirror ComicTagger's normalization step-for-step so the same
  inputs produce the same comparison keys both tools would. The
  23-word article list is lifted verbatim; don't tune per-language
  without re-calibrating against the golden suite.

  **Reviewer heuristics — reject PRs that:**
  - Add a weighted `cover_phash` field back to `Score` or fold
    cover similarity into `score.total`. M4 inverted this
    deliberately.
  - Change any of the cover-Hamming ladder constants
    (`STRONG_SCORE_THRESH`, `MIN_SCORE_THRESH`,
    `MIN_SCORE_DISTANCE`, `MIN_ALTERNATE_SCORE_THRESH`) without
    re-running the golden suite AND adding boundary fixtures.
  - Introduce a new operator-tunable threshold without the full
    settings-registry + `Config` field + `apply_setting` branch +
    UI surface chain. The pattern:
    [`metadata.auto_apply_threshold`](crates/server/src/settings/registry.rs)
    is the template.
  - Read `library.metadata_publisher_blacklist` directly instead
    of `PreFilter::from_library`. The JSON column tolerates bad
    shape; the helper's `as_array().filter_map()` is the only path
    that doesn't panic on operator-written garbage.

  See [`docs/dev/matching-accuracy.md`](docs/dev/matching-accuracy.md)
  for the full pipeline diagram, operator-tunable knob list,
  telemetry recipe, and the fixture-adding playbook.

- **Provider-complete search** (`metadata::provider_status`): every
  search asks every configured provider. A quota-denied provider is
  **owed**, not skipped: `orchestrator::settle_search` parks the run
  `awaiting_quota` with the answering providers' candidates stashed in
  `metadata_run.partial_results` (plus the serialized job), and the
  once-a-minute `jobs::metadata_resume` sweep re-queues the stashed job
  on the **same run** once every owed provider has budget; the loop
  then asks only the owed providers. `metadata_run.provider_status`
  (one `ProviderStatus` per provider: `pending` / `answered` + count /
  `quota` / `failed`) survives finalize and is surfaced on
  `BatchChildRow.providers`, `BatchAggregate.partial` and
  `CandidatesResp.provider_status`; the strong-match auto-apply gate
  refuses a run unless `provider_status::all_answered`.

  **Reviewer heuristic — reject PRs that:**
  - `continue` past a `ProviderError::QuotaExceeded` in a search loop
    without recording `ProviderOutcome::Quota` — the run would finalize
    with that provider silently missing (the pre-2026-10 behaviour).
  - Call `finalize_run` on a run that still has an owed provider, or
    classify / auto-apply off a parked run's stash.
  - Resume a parked run by starting a fresh run instead of
    `resume_parked_run` (re-spends the answered providers' quota and
    changes the batch child's run id). The fresh-run path is only the
    fallback for pre-stash rows.

- **Provider series-boundary divergence**: metadata providers
  disagree on series boundaries — ComicVine "lumps" a run into one
  volume while Metron/GCD "split" a legacy-renumbered relaunch into a
  separate series (e.g. Fantastic Four #600–611). The local series
  stays **whole** (stable `series_id` / issue ids / `normalized_name`,
  so CBL resolution is unaffected); the exception is recorded in
  [`series_provider_range`](crates/entity/src/series_provider_range.rs)
  — per `(series, source)`, an issue-number range → a different
  provider series. The series-level `external_ids` row is the implicit
  whole-series default; a range overrides only the issues it covers.
  - **One resolver**:
    [`metadata::range_map::fold_targets`](crates/server/src/metadata/range_map.rs)
    folds range overrides over the series-level default and answers
    "which provider series does issue N belong to?" Search
    ([`run_issue_search`](crates/server/src/metadata/orchestrator.rs)),
    apply ([`apply_series_via_sidecar`](crates/server/src/metadata/apply.rs)),
    the coverage map, and the issue surface all route through it — don't
    re-derive the effective target ad hoc.
  - **Coverage (detection)**:
    [`metadata::coverage`](crates/server/src/metadata/coverage.rs) is the
    one mechanism that maps a local series onto provider series. Per
    provider (ComicVine, Metron, GCD) it lists candidate series' issues
    (number + cover date; cached 24 h via `coverage::provider_issues`),
    assigns each local issue to the series that lists its number with a
    non-conflicting cover date, and takes a minimum set cover: the
    largest coverer is the main, the rest become `series_provider_range`
    rows. It runs as the `provider_coverage` job — from the series Metadata tab's
    **Analyze coverage**, and after a series match per
    `metadata.coverage_after_series_apply` (`off` | `manual_only` default
    | `all`), seeded with the chosen series. Results are **proposals**:
    nothing is written until Accept unless the job's High-confidence rule
    holds AND `metadata.coverage_auto_accept` is on; user-set ids/ranges
    are never overwritten and stale automatic ranges are only reported.
    Issue numbers go through `canonical_issue_number` (GCD dual legacy
    numbering like `"42 (471)"` → 42; `½` compares as 0.5) — never match
    provider issues by number without the date check.
    [`metadata::auto_split`](crates/server/src/metadata/auto_split.rs)
    remains as the shared range/run library (and the server-side detect
    endpoint); it no longer runs automatically after applies.
    **Split parts (2026-10-13):** a provider may file a mini as one-issue
    series ("52 / World War III Part Four: United We Stand", each "#1").
    `coverage::split_part_name` reads the ordinal; `apply_part_remap`
    re-keys such a listing to it, so local #N maps to Part N. Known /
    bridged candidates are listed *before* the name searches, and a
    candidate the provider names differently from every local name adds
    its base name to the searches (`MAX_PROVIDER_NAME_SEARCHES`), which
    is how the sibling parts are found. **Accept writes per-issue ids**
    (`write_issue_ids`, `set_by = cross_reference`) from the proposal's
    cells for every provider — a range's number is never a part's "#1",
    so the issue id is the only link an apply can use there.
    **Undated issues (2026-10-13):** a local issue with no cover date
    takes the series' known start year (the earliest of the folder year
    and the dated issues numbered *below* it — never a later-numbered
    issue's year, which made Daredevil (1964)'s untagged #1–144 refuse
    the real volume, 2026-11-29) as a *floor* (`LocalCovIssue::fallback_year`,
    `FALLBACK_YEAR_SLACK` = 3): a provider issue dated earlier than
    that is a conflict, never a confirmation. Without it the undated
    52/WW III folder let "World War III" (1952) #1–2 out-cover the
    one-issue parts by number alone.
    **Bridge from linked Metron rows (2026-10-14):** a provider with no
    id of its own is bridged from the linked Metron rows' `cv_id` /
    `gcd_id` (main, then ranges; `MAX_METRON_ROW_BRIDGES` = 4; rows go
    through the metadata cache). The `?cv_id=` cross-reference only
    runs while Metron is unknown, so without this accepting Metron
    first left GCD with no candidates at all.
  - **Year gate**: the issue-search gate uses the mapped sub-series'
    `declared_year` when a range applies (so a 2012 relaunch isn't
    dropped against a 2001 parent), and the *broad/unmapped* path is
    cover-pHash-aware (a cover-confirmed candidate survives a year
    mismatch). The narrowed path stays hard-gated.

  **Reviewer heuristics — reject PRs that:**
  - Write the matched series-level `external_ids` **inside**
    `apply_*_via_sidecar` (the writeback invariant). Persist them in
    the job handler post-apply (`persist_applied_series_external_ids`)
    instead — the writeback rescan only ingests series-level ids at
    series *creation*, so they must be written from the applied
    candidates.
  - Mutate the local `series` row (name/year) to carry a divergent
    range's identity. Series membership is folder-pinned; the splitter
    identity rides in the per-issue composed `<Series>` only (safe —
    the scanner never re-homes on `<Series>` change).
  - Load full `issue::Model`s to read just the number — project the
    columns (`select_only`); `comic_info_raw` is large. List paths that
    render issue cards select
    [`api::issue_card::IssueCardRow`](crates/server/src/api/issue_card.rs)
    (`.into_partial_model::<IssueCardRow>()`), never the full model
    (WP-3.6; plans in `docs/dev/load-testing.md`).

- **Linked reading lists** (linked-reading-lists 1.0): a master list
  links each event list at the issue it is read after (`kind = event`)
  and its next part at its end (`continues`); events stay separate lists
  with their own progress. See
  [`docs/dev/reading-list-links.md`](docs/dev/reading-list-links.md).
  - **Anchors are keyed by issue, never by `cbl_entries.id`.** A refresh
    rewrites every entry row; `cbl::links::reresolve_parent` moves
    `anchor_position_hint` to follow the issue (CV issue id, else series
    / number / volume / year) or marks it `lost`. Same for chapter
    breaks.
  - **Derivation never guesses.** `cbl::derive` places an event only where
    a candidate event list holds the inserted run; an uncovered run is
    reported as unplaced, never assigned. The inline-events CBL export
    likewise leaves lost anchors out.
  - **One resolver**: Up Next detours / return / continues, the back
    link, collection list entries and the OPDS related links all go
    through `api::cbl_link_nav` — don't re-derive "which parent" ad hoc.
    A reading list in a collection is a detour, never inlined into the
    collection's order (`collection_sequence` skips it).

- **Upcoming releases are view-only** (upcoming-releases 1.0): `/upcoming`
  shows Metron's release calendar reconciled with a snapshot of a Mylar
  install. **The Upcoming feature never calls Mylar.** Its only link is
  `POST /integrations/mylar/snapshot` (`bare` group), pushed by
  [`integrations/mylar/folio-mylar-push.py`](integrations/mylar/folio-mylar-push.py)
  from the Mylar host with a single-purpose ingest token
  (`integration_tokens`, digest only). The snapshot path needs no Mylar
  address or key, so an operator's firewall around Mylar never has to
  open for it.
  - **The one exception is add-to-Mylar** (add-to-mylar 1.0, owner's
    decision 2026-11-26): an admin adds a reading list's missing series
    to Mylar from the Resolution tab. It lives in `crate::mylar_control`,
    is off until `integrations.mylar.url` + `integrations.mylar.api_key`
    are stored, and can send only the commands of
    `mylar_control::client::Command` (add, mark wanted / un-want, read
    the wanted list, search now, recheck files, refresh a series).
    Add requests are rows in `mylar_add_request` carried out by the
    once-a-minute `mylar_control::sweep`; the other actions are one
    admin click each, making their one or two calls inline. See
    [`docs/dev/add-to-mylar.md`](docs/dev/add-to-mylar.md).
  - **Two sources, reconciled at read time.** `release_calendar_*`
    (Metron, the daily `ReleaseCalendarSyncJob` plus the once-a-minute
    enrich sweep) and `mylar_*` (the last snapshot, replace-all) are
    joined per request by the pure
    [`upcoming::reconcile`](crates/server/src/upcoming/reconcile.rs)
    (`pair` → `decorate`, stage precedence in library → downloaded →
    snatched → wanted → tracked → announced). Nothing is materialised, so
    no second copy can drift.
    [`upcoming::view::load`](crates/server/src/upcoming/view.rs) is the one
    loader every reader endpoint goes through.
  - **Who sees Mylar data.** Mylar's watchlist spans the whole collection,
    and Folio answers a hidden series exactly as a missing one. So
    `tracked`, the Mylar stages and pull-list-only rows reach only a
    caller for whom `access::sees_whole_library` is true (an admin, or a
    full grant with no age cap); everyone else gets the calendar with "in
    library" for series they can see. The queue, wanted backlog and
    history are admin-only (`GET /admin/integrations/mylar/activity`).
  - **Metron budget.** The calendar jobs read the rate buckets before
    every request (`calendar::budget_ok`) and pause while 8 or fewer per
    minute, or 1,000 or fewer per day, remain. A pause is not a failure.
  - **Cover colours come from the image host, once.** A browser cannot
    sample a Metron cover (no CORS headers), so the sweep's
    `calendar::read_cover_tones` downloads each one once through the
    SSRF-vetted client and stores `release_calendar_issue.cover_tone`
    (`metadata::cover_tone`, shared with library covers). That is an image
    request to `static.metron.cloud`, not a Metron API request: it uses no
    rate bucket and skips the budget gate, bounded by a per-tick cap and a
    daily retry instead.
  - **Off means absent.** With `upcoming.enabled` off the jobs idle, the
    ingest answers 403, the reader endpoints answer empty, and the sidebar
    built-in and the "Out this week" rail are not emitted
    (`sidebar_layout::builtin_available`,
    `saved_views::system_view_available`). Turning it off deletes nothing.

  **Reviewer heuristic — reject PRs that:**
  - Add a Mylar setting beyond the four that exist (`enabled`,
    `stale_after_minutes`, `url`, `api_key`); an HTTP client in
    `upcoming::mylar` or `api::mylar_ingest`; a `Command` variant in
    `mylar_control::client` (nothing that deletes, pauses, refreshes or
    restarts); or any route under `/integrations/mylar` beyond the
    snapshot POST, the token's create / revoke, the read-only activity
    GET, and add-to-Mylar's routes (`requests`, `series`, `test`,
    `wanted-check`, `search`, `series/{id}/recheck|refresh`,
    `issues/{id}/unwant`).
    `crates/server/tests/upcoming_view_only.rs` pins all of these.
  - Add a control that acts on Mylar anywhere but the reading list
    Resolution tab, the admin "Mylar tools" card, and "Add series to
    Mylar" in the Upcoming release dialog (all admin-only; the last is
    shown only when `UpcomingSummaryView.can_add_to_mylar`). Everything
    else on the Upcoming page and the admin activity card stays badges
    and text: no search, retry, un-want or delete there.
  - Call Mylar in a loop from a handler, on a timer, or on page load
    (bulk work goes through the sweep; the wanted check runs on click),
    or return or log the Mylar API key.
  - Show `tracked`, a Mylar stage, a pull-list-only row or watchlist-based
    "my series" membership on a path that did not go through
    `view::load`, or put Mylar's queue or wanted list on a non-admin
    endpoint.
  - Filter, sort or truncate upcoming rows in the browser. Every filter is
    a query param of `GET /upcoming`; weeks page by an opaque cursor.
  - Judge a snapshot's age by anything but `mylar_snapshot.received_at`
    (the sender's clock is not trusted), or let a stale snapshot's
    statuses show without the "as of" time.
  - Add a Metron request to a calendar job without the budget check in
    front of it, or make the list-pass handler return `Err` after a failed
    pass (the backoff on `release_calendar_state` is the retry; `Err`
    would have apalis re-run it straight into the same budget).
  - Add a per-row query to `view::load`. The four reader endpoints cost a
    fixed number of statements
    (`crates/server/tests/upcoming_query_count.rs`).
  - Send a path, download link, indexer name or credential from the push
    script, or read Mylar's HTTP API from it (it opens `mylar.db`
    read-only and nothing else; `test_folio_mylar_push.py` checks the
    payload).

  See [`docs/dev/upcoming-releases.md`](docs/dev/upcoming-releases.md) for
  the architecture and [`docs/install/mylar.md`](docs/install/mylar.md) for
  the operator's setup.

## Editing rules

- Server tests must hit a real DB via `TestApp::spawn()`; never mock sea-orm.
- Don't write to `audit_log` directly — use `crate::audit::record`.
- New endpoints register in **one** place: the module's `routes() ->
  OpenApiRouter<AppState>` function, via the `utoipa_axum::routes!()`
  macro. Each handler carries a `#[utoipa::path(...)]` annotation; the
  macro pulls method+path from it, axum routing AND the OpenAPI spec
  pick the handler up automatically. The module's `routes()` is then
  `.merge(...)`-ed into either the `bare` or `api` group in
  [`build_openapi_router`](crates/server/src/app.rs) (a long-body
  upload goes in a separate `upload_routes()` merged into
  `long_body`; see Routing precedence). There is no
  separate `paths(...)` or `components(schemas(...))` list to maintain
  (audit-remediation M1).
  - **Note:** `routes!(h1, h2)` combines handlers at the **same** path
    under different methods (e.g. `routes!(get_one, update)` →
    `GET + PATCH /admin/users/{id}`). Handlers on different paths
    must go in separate `.routes()` calls.
  - **Per-route layers** (rate-limits etc.): wrap the handler in its
    own sub-router so `route_layer` doesn't leak —
    `OpenApiRouter::new().routes(routes!(h)).route_layer(...)` —
    then `.merge(...)` it.
- After changing API surface, regenerate the OpenAPI spec with
  `just openapi`. The spec emits from the live router (via
  `OpenApiRouter::split_for_parts`), so any handler missing from the
  spec is also missing from the router. `just openapi-check` (CI gate)
  regenerates both `openapi.json` and `types.generated.ts` into temp
  paths and fails if either drifts from the checked-in copy.
- **Handler tracing** (audit-remediation M6): every `pub async fn` in
  `crates/server/src/api/` carries `#[handler]` from `server_macros`
  (above the `#[utoipa::path]` attribute). The macro applies
  `#[tracing::instrument(skip_all, name = "<fn_name>")]` with a
  `user_id` field auto-extracted from `CurrentUser` / `RequireAdmin`
  args. New handlers add the annotation by hand. See
  [docs/dev/logging.md](docs/dev/logging.md) for the full convention.
- **Request-body validation** (audit-remediation M9): request DTOs
  with non-trivial rules derive `garde::Validate` and the handler
  takes `Validated<T>` from
  [`crate::api::extractors`](crates/server/src/api/extractors.rs)
  instead of bare `Json<T>`. Garde failures land on 422 via the
  canonical envelope; malformed JSON stays at 400. For bounded
  enum-shaped query/path params, prefer typed enums (`MarkerKindFilter`,
  `TagMatchMode`, `UserRole`, `UserState`, etc.) over `String`-then-
  validate — serde rejects bad values at deserialize time. Cross-field
  rules where the required-set depends on a discriminator (e.g.
  `saved_views::validate_create`) stay as free functions; every
  semantic-validation failure returns 422 (the parse-shape errors —
  malformed UUID, malformed RFC3339, malformed JSON — stay 400).
  A JSON body that has a rule goes through `Validated<T>` — the
  audit-2026-11 E2 pass moved collection create/rename, issue PATCH,
  external-id add and CBL create (bulk-metadata's `manga` check is
  still inline, tracked debt). **Reviewer heuristic:** a `Json<T>` handler that checks
  `trim().is_empty()`, a range or an allowed-values list by hand is
  the smell — its message can never reach `error.details`, so the
  form cannot bind it. Garde `custom(...)` closures (see
  `issues.rs::in_range`) keep an existing message string when a
  built-in rule would change it. Web forms that keep values in
  component state bind the same details via
  [`collectServerErrors`](web/lib/api/form-errors.ts) (react-hook-form
  forms keep using `applyServerErrors`).
- **Admin-action audit enforcement** (audit-remediation M10.2): the
  `audit-check` binary at `crates/tools/audit-check/` walks every
  handler under `crates/server/src/api/` and fails CI if any
  `RequireAdmin`-gated function returns success without calling
  `record_admin_action!` (or `audit::record(...)`). Read-only admin
  GETs and delegate-pattern wrappers (handlers that thin-wrap an
  audited helper) belong in
  [`allowlist.txt`](crates/tools/audit-check/allowlist.txt) as
  `<file>::<fn>` (file relative to `crates/server/src`, e.g.
  `api/libraries.rs::scan`) with a one-line reason; an entry that names
  no `RequireAdmin` handler fails the check. Run locally via
  `just audit-check`. An admin writing through a `CurrentUser` route to
  something they do not own (a shared reading list under
  `/me/cbl-lists`) is audited too (`admin.cbl_list.*`); the tool cannot
  see that case, so its tests in `tests/shared_lists.rs` guard it.
- Memoize TanStack Query keys via the `queryKeys` registry in
  [web/lib/api/queries.ts](web/lib/api/queries.ts) — don't inline tuples at
  call sites.
- Sidebar nav entries that ship for real should drop `placeholder: true` from
  [web/components/admin/nav.ts](web/components/admin/nav.ts).

## Gitignore quirks

- `.dev-data/*` only matches at repo root. Nested `*/**/.dev-data/` is also
  ignored — important because those nested dirs hold local dev secrets. The
  nested rule must not be `**/.dev-data/`: that also matches the root dir and
  turns the `!.dev-data/dex-config.yaml` re-include into a no-op (the Dex
  config, dev user `admin@example.com` / `admin`, went untracked that way).
- `fixtures/library/` is excluded (CBZ files, non-distributable).

## Where to look

- Architecture decisions per phase: [docs/dev/phase-status.md](docs/dev/phase-status.md)
- Library scanner deep dive: [docs/dev/library-scanner.md](docs/dev/library-scanner.md)
- Load baseline (`just perf-explain` EXPLAIN plans at 50k issues, weekly gate + `expected_seqscans.txt`, `oha` recipes, `IssueCardRow` projection audit): [docs/dev/load-testing.md](docs/dev/load-testing.md)
- Upcoming releases (Metron release calendar + budget gate, view-only Mylar snapshot ingest, read-time reconciliation, who sees Mylar data, the page and its alert surfaces): [docs/dev/upcoming-releases.md](docs/dev/upcoming-releases.md); the Mylar push script's setup: [docs/install/mylar.md](docs/install/mylar.md)
- Add to Mylar (the one way Folio calls Mylar: closed command list, `mylar_add_request` rows, the sweep, the Resolution-tab UI): [docs/dev/add-to-mylar.md](docs/dev/add-to-mylar.md)
- Similar series (signals, IDF weights + caps, neighbour cache + invalidation hooks, per-request ACL / hidden filtering): [docs/dev/similar-series.md](docs/dev/similar-series.md)
- Saved views (filter DSL, per-entity field registry, `filter_series` vs `filter_issues` compiler roots): [docs/dev/saved-views.md](docs/dev/saved-views.md)
- Reader keyboard map: [docs/dev/reader-shortcuts.md](docs/dev/reader-shortcuts.md)
- Dropdown menus (width standard, grouping, separators, phone submenus, destructive placement): [docs/dev/menus.md](docs/dev/menus.md)
- OPDS readiness audit: [docs/dev/opds-audit.md](docs/dev/opds-audit.md)
- Runtime-config split (env vs DB): [docs/dev/runtime-configuration.md](docs/dev/runtime-configuration.md)
- OCR pipeline (detector + recognizer + cache + admin surfaces): [docs/dev/ocr.md](docs/dev/ocr.md)
- Logging conventions (#[handler] macro, severity levels, secret-redaction): [docs/dev/logging.md](docs/dev/logging.md)
- Observability two-stream split (Server vs Library stream; `library_events` manifest + writer/`EventCollector`/retention; `scan_batch`; ring-buffer `domain`/`error_code`): [docs/dev/observability.md](docs/dev/observability.md)
- Local metadata databases (operator-supplied GCD / Local ComicVine SQLite files, `metadata::local_db` modes + probe, admin Local file card): [docs/dev/local-metadata-databases.md](docs/dev/local-metadata-databases.md)
- Entity profiles + library insights (character / team / location / arc pages: lazy Metron → ComicVine profile fetch, `entity_profile` table, `/insights` aggregation): [docs/dev/entity-profiles.md](docs/dev/entity-profiles.md)
- Series relationships (typed inverse-pair edges, `relationships::create_pair`/`delete_pair`, depth-6 cycle-safe CTE chain, ACL-pruned GET, OPDS related links): [docs/dev/series-relationships.md](docs/dev/series-relationships.md)
- Metadata providers architecture: [docs/dev/metadata-providers.md](docs/dev/metadata-providers.md)
- Metadata providers operator guide (API keys, weekly refresh, troubleshooting): [docs/dev/metadata-operator-guide.md](docs/dev/metadata-operator-guide.md)
- Metadata sidecar writeback (DB-canonical → XML-canonical inversion, per-library opt-in, drift surfacing): [docs/dev/metadata-sidecar-writeback.md](docs/dev/metadata-sidecar-writeback.md)
- Damaged pages (RAR pages that fail their checksum: salvage read, placeholder, `issue_damaged_pages` keyed by page CRC, issue badge / reader notice, backups kept): [docs/dev/damaged-pages.md](docs/dev/damaged-pages.md)
- Archive writes and the "files stay clean" invariant (every writer, its `allow_archive_writeback` gate, its test): [docs/dev/archive-writes.md](docs/dev/archive-writes.md)
- Matching accuracy (ComicTagger-derived heuristics, threshold tuning, fixture-adding playbook): [docs/dev/matching-accuracy.md](docs/dev/matching-accuracy.md)
- M0 schema restructure (external_ids + junctions + field_provenance + issue_cover): [docs/dev/schema-restructure.md](docs/dev/schema-restructure.md)
- Catalog sources (CBRO, CMRO, Marvel Guides, UXRO…: where each lives, `cbl::sources` profiles, whole-order import): [docs/dev/catalog-sources.md](docs/dev/catalog-sources.md)
- Dependency policy (what auto-merges, what waits, what alerts; Renovate rules, daily sweep, SBOM): [docs/dev/dependency-management.md](docs/dev/dependency-management.md)
- Deploying a release to the compose host (gated `deploy` job records a GitHub Deployment; the host's `folio-deploy.timer` pulls it): [docs/dev/deploy.md](docs/dev/deploy.md)
- Active plans live under `~/.claude/plans/`; check the auto-memory index for
  what's currently in flight vs. shipped.
