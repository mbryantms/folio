# Reader keyboard, gestures, and mode autodetect

Source of truth for the user-facing reader controls. Spec refs in
`comic-reader-spec.md` §7.

## Keyboard

The keymap is defined in [`web/lib/reader/keybinds.ts`](../../web/lib/reader/keybinds.ts)
and user-customizable under **Settings → Keybinds**. Press `?` from
anywhere in the app to see the live bindings — the global help sheet
([`<GlobalShortcutsSheet>`](../../web/components/GlobalShortcutsSheet.tsx),
mounted at the root layout) opens the route-aware
[`<ShortcutsSheet>`](../../web/components/ShortcutsSheet.tsx) with the
Reader section first when you're at `/read/...` and the Global section
first elsewhere. Both read from the resolved keymap so user overrides
are reflected.

Default bindings — reader scope:

| Default   | Action                     | Notes                                                                                                         |
| --------- | -------------------------- | ------------------------------------------------------------------------------------------------------------- |
| `→`       | Next page                  | Direction-aware (swaps with `←` in RTL)                                                                       |
| `←`       | Previous page              | Direction-aware                                                                                               |
| `Home`    | First page                 | Lands on first spread-group in double-page                                                                    |
| `End`     | Last page                  | Lands on last spread-group in double-page                                                                     |
| `t`       | Toggle controls            | Show/hide chrome (top bar)                                                                                    |
| `f`       | Cycle fit mode             | `width` → `height` → `original` → `contain` (fit screen)                                                      |
| `d`       | Cycle view mode            | `single` → `double` → `webtoon`                                                                               |
| `+`       | Zoom in                    | Ladder 1× → 1.5× → 2× → 3×, re-centered; single + double view                                                 |
| `-`       | Zoom out                   | Walks the same ladder down                                                                                    |
| `0`       | Reset zoom                 | Back to 1×                                                                                                    |
| `m`       | All pages                  | Opens and closes the [page wall](#page-wall)                                                                  |
| `Esc`     | Exit reader                | Returns to where reading started (see [Leaving the reader](#leaving-the-reader))                              |
| `b`       | Bookmark this page         | Toggles a page-0 marker on the current page                                                                   |
| `n`       | Add note                   | Opens the marker editor for a page note                                                                       |
| `h`       | Start highlight            | Begins region selection                                                                                       |
| `x`       | Capture text (OCR)         | Text mode: detected bubbles light up — tap one to OCR it, or drag a box                                       |
| `r`       | Show page text             | Opens the page-text panel: the visible page's OCR text in reading order (see [Accessibility](#accessibility)) |
| `l`       | Show markers in this issue | Opens the marker drawer: every marker on the issue in page order (see [Accessibility](#accessibility))        |
| `s`       | Favorite this page         | Toggles the star/favorite flag                                                                                |
| `o`       | Show / hide markers        | Hides every overlay without deleting data                                                                     |
| `]`       | Next bookmark              | Jumps to the next bookmark-kind marker                                                                        |
| `[`       | Previous bookmark          | Jumps to the previous bookmark-kind marker                                                                    |
| `Shift+N` | Next issue                 | Navigates to the resolver's pick (CBL > series); toasts when caught up                                        |
| `Shift+P` | Previous issue             | Sequential back-nav (pure sort-order; ignores read state); toasts at first issue                              |

Default bindings — global scope (work outside the reader too):

| Default | Action              | Notes                                      |
| ------- | ------------------- | ------------------------------------------ |
| `Mod+K` | Open search         | `Mod` = `⌘` on macOS, `Ctrl` elsewhere     |
| `Mod+,` | Open settings       |                                            |
| `Mod+B` | Toggle sidebar      | Hidden when typing in an input             |
| `/`     | Open search (alias) | Common web convention; not user-rebindable |
| `Alt+T` | Focus latest toast  | Then Tab to action, Enter to fire          |

Reading-list page (a list split into chapters by events or chapter
breaks; outside text fields, not rebindable; source
[`list-shortcuts.ts`](../../web/lib/keyboard/list-shortcuts.ts)):

| Key | Action           | Notes                                                                                                                     |
| --- | ---------------- | ------------------------------------------------------------------------------------------------------------------------- |
| `]` | Next chapter     | Stops at a folded chapter's header without unfolding it; clears a search first; loads pages until an unloaded one renders |
| `[` | Previous chapter | First returns to the start of the current chapter when you're past it, then steps back                                    |

### Always-on (hard-coded, not rebindable)

| Key             | Action                              | Source                                                                                                                                           |
| --------------- | ----------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `Space`         | Next page (regardless of binding)   | OS already claims it for buttons; hard-coded for consistency                                                                                     |
| `?`             | Toggle the keyboard-shortcuts sheet | Help-overlay convention                                                                                                                          |
| `g g`           | First page (alias for `Home`)       | Vim-flavored leader sequence (500 ms window)                                                                                                     |
| `Shift+G`       | Last page (alias for `End`)         | Vim convention                                                                                                                                   |
| `1`–`5`         | Rate the finished issue             | Only while the end-of-issue card is open; a second press on the current value clears. `0` stays zoom-reset. Not while typing in the closing note |
| `Ctrl` + scroll | Zoom at the pointer                 | Continuous, 1×–3×; also a desktop trackpad pinch. Single + double view (see [Zoom](#zoom))                                                       |
| Double-click    | Toggle 2× zoom at the pointer       | Center tap zone; single + double view                                                                                                            |

### While drawing a region (mouse held)

These keys are **only active during an in-progress mouse drag** — after
pressing `h` to enter select-rect mode and holding the mouse button to
draw the rect. Once you release the mouse the region is committed and
the marker editor opens; arrow keys no longer reposition it (and won't
nudge a saved marker either).

The marker overlay listens in capture-phase so it sees these keystrokes
before the reader's page-nav handler does:

| Key              | Action                          |
| ---------------- | ------------------------------- |
| `Esc`            | Cancel the in-progress drag     |
| `←` `→` `↑` `↓`  | Nudge the in-flight rect by 1 % |
| `Shift` + arrows | Nudge by 5 %                    |

The rect is bounds-clamped to `[0, 100]` so a nudge never pushes it off-page.

## Accessibility

WP-4.8 (audit AC-2..AC-5) — what a keyboard or screen-reader user gets:

- **Skip links.** The first two Tab stops in the reader are visually hidden
  until focused: _Show reader controls (T)_ reveals the chrome and moves
  focus onto its first button; _Show page text (R)_ opens the page-text
  panel. On a fine pointer the chrome starts hidden and `inert`, so these
  are the discoverable way in. On a coarse pointer (phone / tablet, no
  `t` key, invisible tap zones) the chrome starts **shown** the first
  time the reader opens and on every open until the user hides it once —
  a tap on the page, `t`, or Esc; that first explicit hide is persisted
  (`reader.v1:chromeDismissed:_default`) and later opens start hidden
  as on desktop (remediation C5, audit N-R3 / AC-2;
  `store.ts::initialChromeVisible`). The 4 s idle auto-hide and the
  double-tap's optimistic toggle are not choices and persist nothing.
  The first-run overlay also says, in words, that `t` (or a tap in the
  center) shows or hides the controls.
- **Page-text panel** (`r`, or the chrome's _Show page text_ button). A
  non-modal side sheet listing the visible page's text in reading order
  (rows top to bottom; within a row left-to-right, or right-to-left for
  RTL). It reuses the server OCR surface in
  [`ocr.md`](ocr.md): `GET …/pages/{n}/text-regions` for the detected
  bubbles, then one `POST …/ocr` (`detect: false`) per bubble, two in
  flight at a time, nested line-inside-block boxes collapsed so nothing is
  read twice (the same de-duplicated boxes text capture draws and taps,
  `lib/reader/text-regions.ts`). Nothing runs until the panel opens — the
  component is a lazy chunk mounted on first open — and results are cached
  per page and region for 30 minutes after the page is left
  (`PAGE_TEXT_GC_MS`), so flipping back during a session is instant
  without a long session keeping every page. In webtoon view a page is
  only read once it has stayed the current page for 0.6 s, and a page
  turned away from has its detection request aborted (client side only;
  the server still finishes the detection). A failed read is
  never cached as "no text": busy / rate-limited / timed-out reads retry
  on their own (bounded, honouring `Retry-After`), and the panel says how
  many regions failed and why, with Try again. Because it is non-modal the reader
  keymap keeps working with focus inside it: `←` / `→` turn the page and
  the text follows; `Esc` closes the panel without leaving the reader.
  Manga-recognizer text carries `lang="ja"` so screen readers switch voice.
  Once the panel has read a page, that page's image `alt` becomes
  `Page N: <first line of the first block>` (trimmed to 120 characters,
  `usePageAltText` in `lib/reader/page-text.ts`) and the `<img>` carries
  the same `lang` as the panel row the line came from; until then, and
  on pages with no readable text, it stays `Page N` (audit N-R4). The
  stored lines are dropped when the reader unmounts.
- **Text-capture proxies.** In text-capture mode (`x`) each detected bubble
  gets a transparent, focusable button in reading order ("Capture text
  region 3 of 7"); Enter runs the same tap-to-OCR capture a pointer tap
  does. The buttons ignore pointer input so drag-select is unaffected.
  Saved region markers already had equivalent proxies (audit E4).
- **Marker drawer** (`l`, or the chrome's _Show markers in this issue_
  button; WP-5.2). A non-modal side sheet listing every bookmark, note,
  favorite and highlight on the issue in page order, with the note body or
  captured text under each. The list is a single Tab stop with roving
  focus: `↑` / `↓` move (wrapping), `Home` / `End` jump to the ends,
  `Enter` / `Space` jump the reader to that marker's page. Those keys are
  kept from the reader keymap while focus is in the list (so `Home` does
  not turn to page 1); markers on the current page carry
  `aria-current="page"`. It reads the per-issue marker cache the overlay
  already fetched, and is a lazy chunk mounted on first open.
- **Axe.** The reader is covered by the Playwright axe pass (WCAG 2.2 AA
  tags) in `web/tests/e2e/reader-flow.spec.ts`, with the chrome hidden, the
  chrome shown, and the page-text panel open.

## Gestures

Powered by `@use-gesture/react` (drag) plus
[`use-wheel-zoom.ts`](../../web/lib/reader/use-wheel-zoom.ts) (wheel /
trackpad pinch). Swipe is disabled in webtoon mode (vertical scroll
owns the interaction there).

| Gesture                        | Action                                                                                                                           |
| ------------------------------ | -------------------------------------------------------------------------------------------------------------------------------- |
| Swipe left / right             | Next / previous page (direction-aware)                                                                                           |
| Drag while zoomed              | Pan the zoomed page / spread (clamped to its edges)                                                                              |
| Double-tap / double-click      | Toggle 2× reader zoom at the tap point (single + double view)                                                                    |
| `Ctrl` + wheel, trackpad pinch | Reader zoom anchored at the pointer (desktop)                                                                                    |
| Touch pinch (phone / tablet)   | Reader zoom about the fingers' midpoint, 1×–3×; both fingers together pan (single + double view; native browser zoom in webtoon) |

Threshold for swipe = 30 px horizontal movement. The `prefers-reduced-motion`
media query disables gesture rubber-banding (still discrete page changes).

**Pinch history.** Pinch cycled fit modes until v0.3.21, then deferred
to native browser pinch-to-zoom so users could read small lettering —
at the cost of the fixed chrome, page line and status-bar backing
scaling with the page (audit N-R9). Since remediation C5 a two-finger
pinch in single and double view is the reader's own transform zoom
(see [Zoom](#zoom)); the fit-mode cycle stays on the `f` key and the
chrome button. Webtoon keeps native pinch, and there the
swipe-to-turn handler is still suppressed while the page is natively
zoomed (`visualViewport.scale > 1`, corroborated by the layout /
visual width ratio) so single-finger pans go to the browser viewport.

### Zoom

Reader zoom is a CSS transform on the page (single view) or the whole
spread (double view), so both pages of a pair and their marker overlays
scale and pan together. Webtoon has no reader zoom (it is width-fit by
construction; ctrl+wheel falls through to the browser there).

- **Desktop pinch / ctrl+wheel (WP-4.2, audit UX-3).** Chromium,
  Firefox and Edge report a trackpad pinch as a `wheel` event with
  `ctrlKey`; macOS Safari reports it as `gesture*` events. Both are
  claimed (`preventDefault`) so they no longer trigger _browser_ page
  zoom — which used to scale the fixed chrome and page line along
  with the art — and instead zoom the page continuously (1×–3×,
  exponential in the wheel delta, one mouse notch ≈ ×1.28) keeping
  the content under the pointer stationary. `gesture*` events are
  only read on fine-pointer devices; on iOS they also fire for a
  two-finger touch pinch, which the touch path below drives instead.
- **Touch pinch (remediation C5, audit N-R9).**
  [`pinch-zoom.ts`](../../web/lib/reader/pinch-zoom.ts), loaded lazily
  on touch-capable devices only (`any-pointer: coarse`,
  `use-pinch-zoom.ts`), binds touch events on the gesture container —
  touch, not pointer, events, for the same standalone-iOS
  pointer-stream wedge every other reader drag surface dodges
  (`coarse-pointer.ts`). When a second finger lands it cancels the
  `touchstart` / `touchmove`, snapshots the zoom, the surface box and
  the fingers' midpoint + distance, and on every move applies
  `applyPinch`: `zoomAboutPoint` to `startScale × dist / startDist`
  about the _starting_ midpoint, then the midpoint's travel as a pan,
  clamped by `clampZoomPan`. The gesture is cumulative from its start
  so the 1× snap can't swallow a slow zoom-in. Lifting leaves the page
  at the final scale; pinching in past 1× lands on the exact identity.
  If the first finger had already started a native `pan-y` scroll when
  the second landed (the browser then delivers uncancelable moves) the
  pinch stands down rather than fight the scroll. The drag layer
  (`useReaderGestures` `isPinching`) ignores the finger that outlives
  a pinch, so the lift never turns a page or drags a stale pan; the
  next single-finger touch starts clean. On coarse-primary devices the
  module also owns WebKit's `gesture*` events (`use-wheel-zoom.ts`
  reads them only on fine pointers): cancelling them is what stops iOS
  Safari's native zoom (it ignores `user-scalable=no`), and a gesture
  with no touch pinch behind it — an iPad trackpad — drives the zoom
  from its cumulative `scale` like a desktop trackpad does. The
  container's `touch-action` (`readerTouchAction`) drops `pinch-zoom`
  while the reader's pinch is live (single / double view, marker mode
  idle) so the browser never scales the fixed chrome, and keeps
  `pan-y pinch-zoom` in webtoon and while drawing a marker. The
  viewport meta is unchanged app-wide (`user-scalable=yes`; axe's
  wcag2aa `meta-viewport` rule runs on the reader in docker-smoke).
  Nothing animates — the transform tracks the fingers 1:1 — so
  `prefers-reduced-motion` has nothing to disable.
- **Keep zoom between pages.** Off by default: zoom resets to 1× on
  every page turn. With **Reader settings → Display → Keep zoom
  between pages** on (cached in localStorage as
  `reader.v1:zoomPersist:_default` and following the account as
  `reader_zoom_persist` — see _Colour filters_ below for the sync
  rules), a page turn keeps the zoom level and lands on the new page's
  reading-order start corner — top-left in LTR, top-right in RTL.
  Changing fit mode, view mode, or entering a marker-selection mode
  always resets to 1×.
- Math lives in [`zoom.ts`](../../web/lib/reader/zoom.ts)
  (`zoomAboutPoint`, `clampZoomPan`, `zoomAfterPageTurn`), with unit
  tests in `web/tests/reader/zoom.test.ts`.

### Colour filters

**Reader settings → Vision** (audit 2026-11 §5 items 22 and 24,
remediation F6 + F7). No keyboard shortcuts: the reader keymap has no
free, consistent slot for six analogue controls, and the sheet is one
`t` + gear away.

| Control    | Range                   | CSS                                                    |
| ---------- | ----------------------- | ------------------------------------------------------ |
| Night mode | on / off                | `invert(1)`                                            |
| Brightness | 50–150 % (step 5)       | `brightness(x)`                                        |
| Contrast   | 50–150 % (step 5)       | `contrast(x)`                                          |
| Grayscale  | 0–100 % (step 5)        | `grayscale(x)`                                         |
| Sepia      | 0–100 % (step 5)        | `sepia(x)`                                             |
| Warmth     | −50 (cool) … +50 (warm) | warm: `sepia(w)`; cool: `invert(1) sepia(w) invert(1)` |

- One composed `filter` is published by the view wrapper as the
  `--reader-filter` custom property and read by the page `<img>`s
  (`PageImage` and the page-turn exit frame, `filter: var(--reader-filter,)`),
  so it lands on the page bitmap only — marker overlays, the webtoon
  footer and the chrome keep their own colours, and no wrapper becomes a
  containing block for `position: fixed` children. The composition and
  the clamps live in [`filters.ts`](../../web/lib/reader/filters.ts)
  (`composeFilter`, `FILTER_RANGES`, `DEFAULT_FILTERS`,
  `READER_FILTER_PROPERTY` / `READER_FILTER_VAR`); only non-default parts
  are emitted and the property is absent at the defaults. Order is fixed — `invert` first so brightness still brightens
  and a warm tint still reads warm on an inverted page; warmth last. Cool
  is a sepia tint between two inversions, which shifts toward blue while
  leaving every other hue in place (`hue-rotate` would turn reds green).
- **Reset filters** (shown only when something is off the default) puts
  all six back in one write.
- **They follow the account** together with _Keep zoom between pages_
  ([`account-prefs-sync.ts`](../../web/lib/reader/account-prefs-sync.ts),
  `reader_brightness` / `reader_sepia` / `reader_grayscale` /
  `reader_invert` / `reader_warmth` / `reader_contrast` /
  `reader_zoom_persist` on `/auth/me` and `PATCH /me/preferences`). The
  rules mirror the per-series slices in `series-prefs-sync.ts`: on open,
  a slice the account has set overwrites the browser's localStorage copy;
  a slice the account has never set (`null`) keeps the browser's value and
  is adopted — folded into the PATCH — on the **first change** made in
  that session, never on read, so a browser that already had a brightness
  keeps it and nobody's setting is overwritten by a default. Writes are
  coalesced (400 ms) into one PATCH per burst of slider changes and
  failures are swallowed: localStorage is the offline cache and the next
  online open adopts what changed. There is no per-series layer for these
  (there never was). Tests: `web/tests/reader/filters.test.ts`,
  `web/tests/dom/reader-settings-filters.test.tsx`,
  `web/tests/dom/reader-store-account-prefs.test.ts`,
  `crates/server/tests/preferences.rs`.

### iOS standalone edge-back guard

In an installed (Home Screen) iOS / iPadOS web app, WebKit turns a
rightward swipe that starts at the left screen edge into history-back,
which used to exit the reader mid-issue (audit UX-10). In that mode
only (`navigator.standalone === true`), a touch that starts in the
left 24 px of the page surface (`EDGE_BACK_INSET_PX`) cancels its
`touchstart`, which suppresses the OS gesture; the swipe still reaches
the reader, so an edge swipe turns the page like any other swipe. A
plain tap in that strip is re-dispatched as the left tap zone (the
cancelled `touchstart` swallows the synthesized click). The guard is
scoped to the page surface (`data-edge-guard` on the tap zones and the
webtoon tap layer), so chrome buttons at the edge keep working; in
webtoon a tap in the strip does nothing. Browser Safari (not
installed) and Android / desktop PWAs are unaffected. Implementation:
[`use-swipe.ts`](../../web/lib/reader/use-swipe.ts).

## Fit modes

| Mode       | Behavior                                                                |
| ---------- | ----------------------------------------------------------------------- |
| `width`    | Page fills the viewport width (scales up if narrower); may scroll down  |
| `height`   | Page fills the safe viewport height; may overflow (and pan) sideways    |
| `original` | Intrinsic pixel size                                                    |
| `contain`  | **Fit screen** — the whole page visible, scaled up or down (audit UX-4) |

`contain` sizes the image to `min(available width, safe viewport height ×
aspect)` using a `--page-ar` custom property PageImage sets from the
server-known page dimensions (or the decoded size), rather than
`object-fit` — the img box stays the rendered art, so marker overlays
still align. In double view each page of a pair is capped at half the
viewport width; webtoon treats `contain` as `width`, and the reader
settings popover greys the **Screen** option out in webtoon with a hint
saying so (audit N-R10). It is selectable
per series (reader settings, `f`) and as the account default fit
(`Settings → Reading`, stored as `default_fit_mode = "contain"`).

With no saved fit at all (no account default, no per-series override on
the server or in the local cache), the reader picks one from the viewport
when it opens (`autoFitMode` in `lib/reader/store.ts`, audit U-05):
`contain` when the window is wider than the opening page would be at full
height (a two-page spread in double view), `width` otherwise, and `width`
in webtoon. The choice is never saved, so it is made again on each open
and each device.

## Progress bar

The thin progress bar under the top chrome (shown when the page line is
off) mirrors in RTL (audit
UX-5): it fills from the right edge, matching page-turn direction and
the page line. The reported value (`aria-valuenow`) is the same in
both directions.

## Tap zones

Always-on, work without gestures:

```text
┌─────────┬─────────┬─────────┐
│  LEFT   │ CHROME  │  RIGHT  │
│  zone   │ toggle  │  zone   │
└─────────┴─────────┴─────────┘
```

Left/right zones are direction-aware: in RTL, the right zone is "previous"
and the left zone is "next". Swipes feel natural in either direction.

## View-mode auto-detect

On first open of a series with no per-series localStorage entry, the reader
resolves the initial view mode (`detectInitialViewMode` in
[`detect.ts`](../../web/lib/reader/detect.ts)):

1. `series.reading_direction = "ttb"` (the series editor's
   **Vertical (webtoon)** option) → **webtoon** (WP-4.2, audit UX-5).
   Series-level intent, so it beats the account default below.
2. The user's `default_view_mode` preference.
3. Page metadata:
   - **webtoon** when median page aspect (height / width) ≥ 2.5 — strong
     tell for vertical strip / webcomic content.
   - **double** when ≥ 10 % of pages carry the `DoublePage` flag, OR when
     median aspect indicates landscape spreads (width / height > 1.2).
   - **single** otherwise.

User toggles always win and persist per series under
`reader:viewMode:<series_id>` in `localStorage`.

## Double-page pairing and manual spread controls

In double-page view the reader walks the issue into _spread groups_
(`web/lib/reader/spreads.ts::computeSpreadGroups`): the cover solo
(when "First page is cover" is on), a page that reads as a spread solo,
everything else in left/right pairs. A page reads as a spread when
ComicInfo flags it `DoublePage` or its aspect ratio is ≥ 1.2.

Offset scans and unflagged spreads defeat both signals, so each user can
correct the pairing per issue (WP-4.3). Overrides **win over** the
`DoublePage` flag and the aspect heuristic:

| Control                                           | Where                                                                                                                                                                        | Effect                                                                                                                                                                                              |
| ------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Per-page mode pill (`Auto` → `Spread` → `Single`) | Page wall, double view only; always shown on overridden and on-screen pages and on every page on a touch (coarse-pointer) device, on hover or focus elsewhere | `Spread`: the page always renders alone. `Single`: the page pairs like an ordinary page even when flagged or landscape.                                                                             |
| "Shift pairing by one"                            | Settings popover → Spreads                                                                                                                                                   | The first page that would start a pair renders solo instead, so every later pair moves by one page (fixes an offset scan). A page that is solo anyway (next to a spread) doesn't consume the shift. |
| "Reset spread overrides for this issue"           | Settings popover → Spreads                                                                                                                                                   | Back to automatic pairing.                                                                                                                                                                          |

Overrides are stored server-side per `(user, issue)` in
`issue_page_overrides` (`GET`/`PUT`/`DELETE
/api/me/issues/{issue_id}/page-overrides`, handler
`crates/server/src/api/page_overrides.rs`), so they follow the user to
every device. `PUT` replaces the whole set; an all-default body deletes
the row. The endpoints enforce the issue's library ACL and age-rating
cap (an invisible issue is a 404). The read page prefetches the row
during SSR so the first paint already pairs with it; the page wall,
reader and settings popover share one TanStack query
(`queryKeys.issuePageOverrides`) and the mutations update it
optimistically. There is no keyboard shortcut; from the keyboard, the
pills of the on-screen page(s) and of every overridden page are tab
stops, and any other thumb's pill sits right after that thumb in the tab
order while the thumb (or the pill) has focus — focus a thumb, press
`Tab`, press `Enter` to cycle its pairing. The pill's label reads the
current pairing and the one a press would set. On touch the pill carries
the standard invisible 44px tap area (`folio-tap`,
[`phone-layout.md`](phone-layout.md) rule 9) without growing.

## Direction auto-detect

Five-layer resolution chain (highest-priority first), shipped in
`~/.claude/plans/manga-and-bulk-metadata-1.0.md` M1+M2:

1. ComicInfo `Manga=YesAndRightToLeft` on the issue → **RTL** (always
   wins — author intent).
2. `series.reading_direction` override → admin-set per-series, or
   auto-set by the M3 scanner heuristic when ≥80% of the series's
   issues declare manga.
3. The user's `default_reading_direction` profile preference (set
   via the user menu, stored on `users.default_reading_direction`)
   → `ltr` / `rtl` / null=auto.
4. The parent library's `default_reading_direction` (newly consulted
   by M1).
5. Fallback → **LTR**.

Unrecognized values at any layer (`"auto"`, etc.) are treated as "no
opinion" and the chain falls through to the next signal. The series
layer's `"ttb"` is a layout choice — it selects webtoon view (see
[View-mode auto-detect](#view-mode-auto-detect)) — so it is also "no
opinion" for page-turn direction.

Per-series localStorage choice (`reader:direction:<series_id>`)
overrides all five when present — client-side only, not synced
across devices. Server-side per-series sync is deferred (R4).

## Page line

One tick per page along the bottom edge (`EdgeLine.tsx`, in the lazy
top-bar chunk; pure maths in [`scrub.ts`](../../web/lib/reader/scrub.ts)).
The pages on screen are the tall ticks, and a dot sits over each marked
page. An issue with no room for a tick per page (under 4 px apart) gets a
continuous bar instead. In RTL it runs right to left.

- **Mouse:** hover to preview, click or drag to go. The page turns on
  release, so crossing a long issue does not load every page. The raised
  pages belong to the line: move up onto them to keep browsing sideways, and
  click to go to the middle one. Straying off for a moment (250 ms) keeps
  them up, and the controls stay up with them.
- **Touch only browses** (`PageBrowser.tsx`). Touching or dragging the line
  raises the pages over a dimmed page, and they stay when the finger lifts.
  Swipe them to move page by page, then tap one or **Go to page N**. **Stay
  on page N**, a tap on the page behind, or Escape closes it. The open page
  never changes until one is chosen, so looking around cannot lose it.
  While dragging the line, raise the finger to scrub more slowly.
- The fan (`PageFan.tsx`) is placed by a fractional page that follows its
  target (`glideStep`), so cards slide and trade size as the page changes.
  A long jump runs past at most eight. Cards are sized to the viewport
  (`fanCardWidth`): 108 to 168 px wide, about a quarter of its height. Reduced motion skips the glide.
- Thumbnails load ahead ([`page-thumbs.ts`](../../web/lib/reader/page-thumbs.ts)),
  nearest page first: 30 pages each way once the line has been up for a
  moment, the whole issue once it is used. One the server is still making
  is asked for again, and its card shows the page number meanwhile.
- **Keyboard:** it is a slider. Arrows step by page or spread, PageUp /
  PageDown by ten percent of the issue, Home / End go to the ends. The
  controls stay up while it is dragged, focused or browsing.
- It sits above the iPhone home indicator (`--safe-bottom`), where a
  sideways swipe would switch apps.

**Setting** (reader settings and Settings → Reading, "Page line"): `off`,
`controls` (with the top bar; the default) or `always`. One account-wide
value, `users.reader_page_line` (null = never chosen), synced like the
display filters by `account-prefs-sync.ts`. Whether the line is on screen
is derived from the setting and the top bar (`pageLineShown`), so nothing
else can leave it open or closed. `always` reserves a lane under the page
(`--reader-bottom` in `globals.css`), so the line never covers the art.
The progress bar under the top bar shows only when the line is `off`.

**Back to page N** (`BackToPage.tsx`, [`jump-back.ts`](../../web/lib/reader/jump-back.ts)):
after a jump of more than one page from the line or the page wall, a button
offers the page you left. Several jumps in a row keep the first one. It
goes away when used or after three page turns.

## Page wall

The "All pages" button in the reader controls opens every page of the
issue as a full-screen grid (`PageWall.tsx`, a lazy chunk; pure
logic in [`page-wall-grid.ts`](../../web/lib/reader/page-wall-grid.ts)). On a phone
narrower than 390 px, or when the incognito chip, the RTL chip or a
spread's page range needs the room, the button moves into the More menu.

- Choosing a page goes to it and closes the wall. Esc or the close button
  returns to the page that was open, with focus back on the button.
- Filters: **All**, **Ahead** (pages after the open one), **Marked** (any
  marker) and **Spreads** (double pages, plus pages forced single so a
  correction can be undone). Each opening starts on All. There is no
  "Unread" filter because progress stores how far a read got, not which
  pages were seen.
- Keyboard: the grid is one tab stop. Arrows move between tiles by what is
  on screen, Home / End go to the first / last, Enter opens the page. In
  double view, Tab from a tile reaches its pairing pill.
- The wall is modal: reader shortcuts are off while it is open, except `m`,
  which closes it (`use-keymap.ts` checks its open flag). The keybind's id
  is still `togglePageStrip`, so remapped keys keep working.
- Tiles use the small page thumbnails (`?variant=strip`) with native lazy
  loading, so downloaded issues show them offline.

Thumbnails come from `GET /issues/{id}/pages/{n}/thumb`: generated on first
request and kept at `/data/thumbs/<issue_id>/`. The marker colors are shared
with the page line (`PageThumbParts.tsx`).

## Next-issue resolver

`Shift+N`, the end-of-issue card (auto-shown on the last page), and
`Shift+P` (back-navigation) all ask the same family of server
resolvers. The endpoints are `GET /issues/{issue_id}/next-up` and
`GET /issues/{issue_id}/prev-up`, each taking an optional list context:
`?collection=<saved_view_id>` (a user collection) or
`?cbl=<saved_view_id>` (a CBL reading list). Both share the response
shape (`NextUpView`) and resolution order:

1. **Collection** — if `?collection=<saved_view_id>` is one of the
   user's collections AND the current issue is in its reading order
   (directly, or through a series entry), return the next-unfinished
   issue after the current position. The reading order is built by
   `api::collection_sequence`: issue entries as themselves, series
   entries expanded to the series' active issues (main run first,
   then the specials), duplicates kept at their first slot.
2. **CBL** — if `?cbl=<saved_view_id>` resolves to a saved view the
   user can see with `kind='cbl'` AND the current issue is in that
   list, return the next-unfinished entry after the current position.
3. **Series** — otherwise (or after a list fallthrough), walk the
   current issue's series in sort order and return the first
   ACL-visible not-finished issue strictly after the current one.
4. **None** — every branch dry: the response carries `source: "none"`
   and the end-of-issue card renders the caught-up empty state.

The list context is carried by the query param on the reader URL —
`?cbl=` is produced by every CBL → reader/issue link (`<CblIssueCard>`,
`<CblWindowCard>`, the CBL detail page); `?collection=` by the
collection page's **Start reading / Continue** button, whose target
comes from `GET /me/collections/{id}/next-up` (first unfinished issue
in the same reading order). When the resolver picks the list's next,
the next reader URL forwards the param; a series fallthrough strips it
so the reader resets to series-only context. The end-of-issue card and
the webtoon footer show "Issue N of M in {list}" for either context
(`nextUpListSubtitle`).

When the param is _stale_ (the list exists but the current issue isn't
in it — e.g., the entry was deleted, or the collection was edited
mid-read), the server returns `cbl_param_was_stale: true` /
`collection_param_was_stale: true` and the web layer strips the param
from the current URL via `router.replace`, so a page refresh / shared
link no longer carries the dead reference. For a collection the reader
also toasts that it is continuing in series order (post-audit D7).

### prev-up semantic differences

`prev-up` mirrors the URL contract and response shape but has two
behavioral differences vs. `next-up`:

1. **No `finished` filter.** Prev is pure sequence navigation — a
   user pressing `Shift+P` is asking to back up one step, not to
   find an unread issue. If the user is on issue 5 and issues 3-4
   are already finished, `prev-up` returns issue 4.
2. **`fallback_suggestion` is never populated.** "You're already at
   the start, here's an unrelated suggestion" doesn't make sense;
   the field stays null for prev results.

Resolver, helpers, and tests live in
[`crates/server/src/api/next_up.rs`](../../crates/server/src/api/next_up.rs)
(`next_up` + `prev_up` handlers share the file); the web side is the
`useNextUp` / `usePrevUp` hooks in
[`web/lib/api/queries.ts`](../../web/lib/api/queries.ts).

### Resolver telemetry

Two Prometheus metrics exposed at `/metrics`:

| Metric                                 | Type      | Labels                               | What it measures                                                                                                                                                                                                                                    |
| -------------------------------------- | --------- | ------------------------------------ | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `folio_reader_next_up_resolved_total`  | counter   | `source` ∈ {`cbl`, `series`, `none`} | One increment per resolution; lets you see the CBL/series/caught-up mix per user activity.                                                                                                                                                          |
| `folio_reader_next_up_latency_seconds` | histogram | none                                 | End-to-end handler latency on every return path (Drop-on-exit timer in [`next_up.rs`](../../crates/server/src/api/next_up.rs)). Default Prometheus buckets cover 5 ms → 10 s — the series-walk worst case (large libraries) lives at the upper end. |
| `folio_reader_prev_up_resolved_total`  | counter   | `source` ∈ {`cbl`, `series`, `none`} | Sibling of the next-up counter; lets you compare nav direction usage.                                                                                                                                                                               |
| `folio_reader_prev_up_latency_seconds` | histogram | none                                 | Same shape as the next-up histogram; same `LatencyTimer` instrumentation pattern.                                                                                                                                                                   |

## Leaving the reader

Every exit (the chrome's back arrow, `Esc`, the end-of-issue card's and
the webtoon footer's Exit reader) goes through `exitReader` in
[`lib/ui/back-flight.ts`](../../web/lib/ui/back-flight.ts) (audit U-02).
The in-app history tracker there knows the page the tab was on before the
reader (a home rail, a series grid, a reading list, search), and the exit
goes back through the history to it, so it returns with its scroll
position and the reader sits forward of it: Back from there does not
reopen the reader. On a cold load (the reader opened from a link or a
refresh, nothing tracked) the exit replaces the reader with the issue
page instead.

Next and previous issue (`Shift+N` / `Shift+P`, the end card, the webtoon
footer, the end card's suggestion tile) replace the reader's history
entry rather than push one, and tell the tracker (`noteReplace`), so
however many issues are read in a row the reader is one entry and the
exit target stays the original page. The end card's "Go to issue page"
links replace the reader entry too. The offline shell (`/downloads`)
does the same within its own document: the next issue replaces the URL,
and the exit goes back to the list when the reader was opened from it,
else replaces the reader with the list.

## See also

- Full audit + recommendations:
  [`docs/dev/keyboard-shortcuts-audit.md`](keyboard-shortcuts-audit.md)
- Settings UI for rebinding: `Settings → Keybinds`
  ([`KeybindEditor.tsx`](../../web/components/settings/KeybindEditor.tsx))
