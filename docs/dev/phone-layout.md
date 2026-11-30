# Phone layout (< `sm`)

How list and detail pages compose their top-of-page chrome on phones,
and the primitives that make a page phone-ready. "Phone" means below
Tailwind's `sm` breakpoint (639px and narrower); the shell's `<main>` is
`px-4` there, so content is ~358px wide on a 390px device.

## The problem this solves

Every grid page used to render one desktop toolbar made of `h-9`
controls inside `flex-wrap`. At 358px the row folded: the library grid
showed title, Series/Issues, search, sort + order + Filters, Save as
view, Select + card size and a two-row A–Z strip — eight rows, ~60% of
the first screen — before the first cover. Nothing was sticky, so the
cost was paid up front with no later benefit. The same shape repeated
on bookmarks, CBL views, system views, the series page and the entity
indexes.

## Rules

0. **One top bar.** Below `md` the library shell renders no topbar
   (`MainShell`'s `<header>` is `hidden md:flex`; the shell root carries
   `data-phone-topbar="hidden"`). The page's own control row is the top
   bar, and the bottom tab bar (Home · Library · Search · Bookmarks ·
   More) is the app frame: no "Folio" wordmark on a phone, the home-screen
   icon and the tab bar carry the identity, as in a native app. The
   Search tab opens the global `SearchModal` as a sheet from the top
   edge (rule 4), not a page. Inside the
   shell `globals.css` collapses `--topbar-h` to `--safe-top` under `48rem`,
   so a row that pins with `top-(--topbar-h)` pins at the status bar with
   no change of its own, and `SidebarInset` pads `--safe-top` so the first
   row clears the notch in the installed app. A page whose bar is its
   first element (Home, Bookmarks: the title rides in `leading`) passes
   `pageTop`, which pulls the bar up over the column's 1.5rem page
   padding so it sits at the status bar with no dead band above it;
   pages with a title block or hero above the bar leave the padding.
   The admin / settings shell
   keeps its topbar (hamburger + search) because it has no bottom bar.
   Before this (phone-chrome-1.0, 2026-10-30) every page stacked the
   16px "Folio" bar over a 20px page title with a magnifier in each.
1. **Two compositions, not one that wraps.** Desktop markup stays as
   is and gets `max-sm:hidden`; the phone composition is added next to
   it with `sm:hidden`. They never both render, and the desktop output
   is unchanged.
2. **One control row on phones.** `PhoneControlsBar` is the row:
   icons for search / sort / filters / View options, an optional leading
   slot (mode toggle, stats pills, item count) and one optional inline
   `primary` icon (CBL's Up Next, a collection's Continue). Anything
   secondary — cover size, Select, Save as view, Clear filters — goes in
   the View options bottom sheet via `menu={(close) => …}`.

   **Two menu icons, two meanings, at every width.** The four-squares
   glyph (`LayoutGrid`) is _View options_: a panel of presentation
   settings (cover size, collection badges, layout) plus the grid-wide
   tools above. It is `CoverSizeOptions`' popover on desktop (bookmarks:
   `CardSizeOptions`, their own size) and the bar's bottom sheet on
   phones, and the bar's trigger defaults to that glyph. `⋯` is _More actions_ on the page's subject — Edit, Export,
   Pin, Refresh — and is a dropdown list at every width (`ViewHeader`,
   `PageActionsMenu`). So the same icon always opens the same kind of
   surface, and a page never shows two `⋯`.

3. **What pins is decided by content, not by width.** A control row
   pins under the topbar at every width if and only if it holds tools
   you need _while scrolling_: search, sort, filters, bulk selection —
   and, on a rails page (Home, custom pages), the density control, since
   you tune cover size while browsing a long stack of rails. Everything
   else scrolls away — titles, descriptions, breadcrumbs, tab strips,
   chip rows, the A–Z rail, and one-time settings in a title row such as
   Continue and `⋯` (a grid's cover size and `⋯` ride in the pinned row
   when the page has one, but never earn a row by themselves). So the
   library grid, bookmarks, CBL reading lists, the series Issues panel
   and the rails pages pin their row; filter / system / collection
   views, search and the indexes do not. A mid-page row (the Issues panel) still qualifies: `sticky`
   only engages once the page has scrolled to it, so it never covers
   the hero.

   One pinned band per page, same offset and material everywhere:
   `top-(--topbar-h)`, `CHROME_BAND_CLASS`, `z-20`, border / backdrop
   only once actually held. Below `sm` that band is `PhoneControlsBar`
   (sticky by default; the page title may ride in its `leading` slot
   when the page hides its header — bookmarks, the Issues panel — so
   the band stays the only pinned thing). From `sm` up it is
   `StickyToolbarRow` (`components/library/StickyToolbarRow.tsx`), the
   row the desktop controls live in: it pins only while it fits on one
   line (`useStickyToolbar`'s `ResizeObserver` guard — a toolbar that has
   wrapped on an iPad with the sidebar open stays in flow rather than
   pinning 100px of chrome) and only while `enabled`. Pass
   `enabled={!selection.selectMode}` to the row and
   `hidden={selection.selectMode}` to the bar: `SelectionToolbar` is
   sticky at the same offset and owns the band while selecting. Do not
   put a qualifying row inside `PageHeader`'s actions or a title row —
   it would scroll away with the title. Rows that only hold card size,
   Continue or `⋯` stay in the title row at every width.

4. **No second search box.** Global search is the bottom tab bar's
   **Search** tab, which opens the same `SearchModal` as desktop's ⌘K
   and topbar field: below `sm` the dialog is a sheet pinned to the top
   edge under the status bar, full width, input focused, with a Cancel
   beside the input (no Escape key on a phone; the backdrop is under
   the keyboard) and no corner close button at any width (it overlaid
   the input). Live results and recent searches are one tap away; the
   sheet's footer leads to the `/search` page, which is the full-results
   destination and, with nothing typed, shows recent searches rather
   than a rail of "Awaiting query" placeholders. The bottom bar warms
   the modal's lazy chunk on phones so the first tap opens it inside
   the gesture. The shell topbar, which holds the global search field
   from `md` up, does not render below `md` (rule 0). On phones a page-local search is the bar's 🔍 icon, which expands
   to an input in place with a Cancel button. The bar keeps keystrokes
   local, so pass the caller's debounced value.
5. **A–Z is a vertical scrubber.** `AtoZScrubber` pins `#` + A–Z to the
   right edge between the topbar and the bottom tab bar (tap to jump,
   drag to scrub with a preview bubble, commit on release, tap the
   active letter to clear). Give the desktop `AtoZJumpRail`
   `max-sm:hidden` and reserve the index column on the grid with
   `max-sm:pr-2` (the 20px rail already overlaps the 16px shell gutter), so the glyphs sit
   ~11px off the covers and ~7px off the bezel like the system index.
6. **Chips scroll, they don't wrap.** `ActiveChips` is a single
   horizontally scrolling row on phones (`-mx-4 px-4` so it runs edge
   to edge, scrollbar hidden). Tab strips already do this via
   `TabsList` — never add `flex-wrap` to one, it is `h-9 overflow-x-auto`
   and wrapped tabs are clipped.
7. **Headers shrink, descriptions clamp.** `PageHeader` / `ViewHeader`
   titles are `max-sm:text-xl`, descriptions `max-sm:text-xs
max-sm:line-clamp-2`; `PageHeader` takes `phoneDescription="hidden"`
   for pages whose description only restates the title. Breadcrumbs,
   eyebrows and item counts that duplicate the title or the bottom tab
   bar are `max-sm:hidden`. When that leaves the phone header as a bare
   title above a bar that has no leading content of its own, fold the
   title into the bar: give `PageHeader` `className="max-sm:hidden"` and
   pass an `<h1>` as the bar's `leading` (bookmarks). Title and controls
   then share one sticky row instead of two stacked bordered bands; the
   desktop header is untouched.
8. **Two columns minimum, and the row is always full.** Every cover
   grid uses `COVER_GRID_COLUMNS` (`lib/library/cover-size.ts`):
   `repeat(auto-fill, minmax(min(var(--cover-min, 160px), calc(50% - 0.5rem)), 1fr))`
   and the virtualized library grid applies the same half-row cap in
   `computeColumnsPerRow` (down to 96px cards), so a large saved cover
   size or the reserved A–Z column can never collapse a phone grid to
   one column; desktop is unaffected because half a wide column exceeds
   any cover size. The `1fr` maximum stretches the columns over whatever
   the gaps leave, so a row never ends in a blank strip. The size itself
   is one app-wide setting chosen as _covers per row_ — see
   [One cover size](#one-cover-size).
9. **One visible size, an invisible touch target.** Controls keep
   shadcn's size on every pointer — 36px toolbar controls and tab strip,
   28px chips — so iPad looks like desktop and no toolbar is taller than
   the tabs beside it. Under `(pointer: coarse)` `globals.css` gives
   every pristine shadcn control by its `data-slot` (`button`,
   `select-trigger`, `tabs-trigger`, `checkbox`, `switch`, …; the files
   under `components/ui/` are vendored verbatim and never carry a Folio
   class), plus `.folio-control` (`NativeSelect`, segmented groups, the
   CBL header pills) and `.folio-tap` (filter pills, segment buttons,
   card kebabs) on Folio-authored controls, a transparent `::after` tap
   area 44px tall and 4px wider
   on each side — Apple's 44pt minimum met the way Apple and Material
   meet it, by a hit region larger than the drawn control. The 8px
   toolbar gap keeps neighbouring tap areas from overlapping. A text
   field or native select cannot carry a pseudo-element and stays its
   36px box; as a wide target that is fine. Never floor the box itself
   (`min-height: 44px` was tried and made every toolbar taller than the
   tab strip). A new small interactive element that is not a `<Button>`
   must carry `folio-tap`; Playwright reports the tap area only with
   `hasTouch: true` by probing `getComputedStyle(el, "::after")`. The
   fine-pointer half of the same rule: a toolbar `<Button>` is
   `size="toolbar"` — `h-9` at the base 14px text, matching the
   `<Input>` / `<NativeSelect>` beside it — never `size="sm"` (32px at
   12px), and never `size="sm"` with an `h-9` override, which fixed the
   height but left the label two sizes smaller than the input. The shared controls — `SelectModeButton`,
   `NotesExportMenu`, `CoverSizeOptions`, `CardSizeOptions`, `AddWidgetMenu`, the `/log`
   `ActivityRangeSelector` — bake it in; `tests/dom/toolbar-row-height.test.tsx`
   guards them.
10. **Prefer CSS to JS.** Use `max-sm:` / `sm:` whenever the difference
    is presentational. `useIsPhone()` (`lib/ui/use-is-phone.ts`,
    `useSyncExternalStore` on `(max-width: 639px)`, `false` on SSR) is
    for the rare case where the component _tree_ differs; it is the
    single copy shared by the reader chrome and the toaster.

A control that _contains_ controls (a segmented group: `role="group"`
with buttons inside) carries `folio-control` for the row's sake but
gets no tap area of its own — `globals.css` suppresses the
pseudo-element on a `.folio-control:has(button, …)`, because it would
paint above the children and take their taps. The children carry
`folio-tap` / `folio-button` and their own tap areas.

A horizontal strip of such controls (`TabsList`, `SegmentedControl`, the
phone chip rows) must be `overflow-x-auto overflow-y-hidden`: with
`overflow-x-auto` alone the tap areas poking past the strip give it a few
px of vertical scroll, and iOS lets a finger drag the labels up and down
inside the bar. Inside a strip the tap area is bounded by the strip's
height (36px); the horizontal +4px each side still applies.

11. **One control order, every width.** Reading left to right, a
    control row is _what you are looking at_, then _how it is narrowed_,
    then _what you can do_:

    - **Left, in flow:** scope (the Series / Issues toggle, the phone
      title, a CBL's stats pills, a collection's item count) → search →
      sort (+ order) → Filters → the buttons filters produce (Save as
      view, Clear filters, active chips).
    - **Right, `ml-auto`, in this fixed order:** the page's primary action
      (Up Next, Continue) → Select → ▦ View options → `⋯` More actions.
      `⋯` is always the rightmost control and ▦ always sits beside it;
      Select sits before ▦ because ▦'s sheet is where Select lives on
      phones. Export, Fetch metadata, Download, Edit and Pin are `⋯`
      items, never standalone buttons (rule 2).

    `PhoneControlsBar` renders the same order on its own: `leading`
    (scope) on the left, then 🔍 · ⇅ · ⚲ · `primary` · ▦ · `more` on the
    right. Pass the `⋯` menu as `more`, never as `primary`, so it lands
    after ▦ as it does on desktop. A `ViewHeader` title row keeps the
    order too: `extraActions` are `[count] [primary] [Select] [▦]` and
    the header appends `[Built-in] [⋯]`. Standardised 2026-10-31
    (bookmarks, library, home and custom pages, CBL, saved views).

## One cover size

Every cover surface — library grid, Home and custom-page rails, saved
views, search, the series Issues panel and Related tab, creator and
entity pages, the loading skeletons — shares one size, at every width.
Bookmarks are the exception: their cards are page thumbnails, so they
keep their own px slider (`CardSizeOptions`, key
`folio.bookmarks.cardSize`). The collection and saved-view tile boards
(`CollectionsIndex`, `GroupedViewsBoard`'s `large` grid) are not cover
surfaces either: a tile is a fixed 15rem card with a title and counts,
so those grids keep `repeat(auto-fill, 15rem)` and ignore the setting.

- **The library row drives it.** `CoverSizeSync` (mounted in
  `MainShell`) measures the content box of `#main-content`, the row the
  library grid lays out in. The control is a slider over **covers per
  row** of that row (`coverStops`: every count whose cover is 100–300px
  wide), labelled "N per row", Compact to Roomy. Each stop is a layout
  that fills the row exactly, so no stop leaves a blank strip at the
  row's end.
- **What is stored** is a target width in px, not the count
  (`folio.cover.size`; `coverTargetForColumns` picks the middle of the
  band that yields the chosen count, so a scrollbar or a few px of
  layout shift cannot tip the count). A different window or device
  re-derives its own count from the same target; a resize re-counts
  without changing the setting. `folio.libraryGrid.cardSize` (the old
  library slider) seeds it once; the other per-surface keys are ignored.
- **Grids** use `COVER_GRID_STYLE`, which reads `--cover-min` (the
  target) from `<html>`. **Rails and strips** use `COVER_ITEM_STYLE` /
  `<HorizontalScrollRail coverSized>`, which read `--cover-w`: the
  library grid's real column width, so a rail cover is exactly as wide
  as a grid cover. Both variables are set before first paint by
  `COVER_SIZE_BOOTSTRAP` (inline script in `app/layout.tsx`;
  `folio.cover.width` carries the last measured width) and kept current
  by the store in `components/library/use-cover-size.ts`. The store
  sets the variables on every change but writes `folio.cover.width` at
  most once per 250 ms while a window is being dragged. A cover grid's
  gap is always `gap-4`: the stops assume 16px between columns.
- **In code:** `<CoverSizeOptions />` (desktop popover) and
  `<CoverSizeFields fieldId=… />` (phone sheet) take no size props.
  `useCoverTarget()` is for layout math over a surface's own measured
  width (`VirtualizedCardGrid`, the Related tab); `getCoverWidth()` is
  for effects. Do not add a per-surface size key or a fixed-track grid
  (`repeat(auto-fill, <px>)`) — that is what left the blank strip.
- **The glide.** A change through the control snapshots the cards
  (`captureCardLayout`) and plays the FLIP after the commit
  (`lib/ui/card-flip.ts`); a width change (resize, sidebar toggle) does
  not animate.

Tests: `tests/library/cover-size.test.ts` (stops, targets, bootstrap),
`tests/dom/cover-size-store.test.tsx` (store, sync, glide, the control)
and `tests/dom/card-size-sync.test.tsx` (the bookmarks slider stays
independent).

## Primitives

| Piece                      | File                                         | Notes                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| -------------------------- | -------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `PhoneControlsBar`         | `components/library/PhoneControlsBar.tsx`    | `leading`, `search`, `sort` (bottom sheet with radio list + asc/desc), `filters {count,onOpen}`, `primary`, `menu(close)`, `sticky`, `hidden`. `sort.onChange` is untyped (`string`); narrow it back to your sort union.                                                                                                                                                                                                                  |
| `PhoneMenuAction`          | same file                                    | Full-width `h-11` row button for the View options sheet; supports `asChild` for download links.                                                                                                                                                                                                                                                                                                                                           |
| `CoverSizeFields`          | `components/library/CoverSizeOptions.tsx`    | The app-wide cover-size popover's body ("N per row" slider, collection-dot switch, Reset) for use inside the sheet. Takes only a unique `fieldId`; the size lives in `use-cover-size.ts`.                                                                                                                                                                                                                                                 |
| `CardSizeFields`           | `components/library/CardSizeOptions.tsx`     | Bookmarks only: the same body over a px slider with its own key (`folio.bookmarks.cardSize`).                                                                                                                                                                                                                                                                                                                                             |
| `AtoZScrubber`             | `components/library/AtoZScrubber.tsx`        | Same `value` / `onSelect` contract as `AtoZJumpRail`.                                                                                                                                                                                                                                                                                                                                                                                     |
| `ModeSegmentedToggle`      | `components/library/LibraryGridToolbar.tsx`  | Series ⇄ Issues segmented control for the bar's leading slot.                                                                                                                                                                                                                                                                                                                                                                             |
| `StickyToolbarRow`         | `components/library/StickyToolbarRow.tsx`    | The `sm`-and-up pinned control row (rule 3): `enabled`, `className`, extra `data-*` pass through. Wraps `useStickyToolbar`; `data-sticky` / `data-stuck` report state. Edge to edge in the shell column.                                                                                                                                                                                                                                  |
| `useIsPhone`               | `lib/ui/use-is-phone.ts`                     | See rule 8.                                                                                                                                                                                                                                                                                                                                                                                                                               |
| `ViewActionsMenu`          | `components/saved-views/ViewActionsMenu.tsx` | The saved view's `⋯` dropdown (Edit, `extraMenuItems`, Sidebar, Pin). `ViewHeader` renders it inline by default; `actions="none"` lets a page place it in its control row instead (CBL).                                                                                                                                                                                                                                                  |
| `ViewHeader.phoneControls` | `components/saved-views/ViewHeader.tsx`      | `phoneControlsPlacement="row"` (default) renders the bar as a sibling _after_ the header so it can stick — for bars with search or a leading slot (CBL). `"inline"` puts it in the title row beside the `⋯` actions menu — for single-icon bars (pass `sticky={false}`; the bar's trigger is already the four-squares glyph, so it never reads as a second `⋯`). `extraActions` are `max-sm:hidden`; the `⋯` menu and Built-in chip stay. |

## Page-by-page

- **Home and custom pages** (`PageRails`): from `sm` up the heading
  (title + description) is in flow and a `StickyToolbarRow` beneath it
  carries cover size + `⋯`, right aligned; below `sm` the title rides in
  the sticky bar's leading slot beside View options (cover size as a
  sheet) and `⋯`, with the description following in flow. The bar is
  the first element, so it is `pageTop` (flush with the status bar). Inline
  title editing is `sm`-and-up; phones rename through `⋯`.
- **Library grid** (`LibraryGridView`): title (`text-xl`) + count, sticky
  bar `[Series|Issues] … [🔍][⇅][⚲][▦]`, chips row, grid with the
  scrubber in series mode. The View options sheet holds cover size,
  Select, Save as view, Clear filters.
- **Saved views** (filter / issue filter / collection / CBL / system):
  `ViewHeader` title row with the cover-size icon and `⋯`, clamped
  description. Filter, issue-filter, collection and system views place
  the bar inline in the title row (one row total), with cover size and
  Select in its View options sheet; collection shows the item count in
  `leading` and Continue as `primary`. CBL's title
  row is title-only (`actions="none"`): everything else rides in the
  one pinned control row at every width — the stats pills in
  `leading`, search, Up Next and the `⋯` (`ViewActionsMenu`) as
  `primary` on phones; from `sm` up a `StickyToolbarRow` with Up Next,
  search, cover size, Select, then the pills and `⋯` on the right. System
  views hide the breadcrumb and eyebrow.
- **Series detail**: cover beside the title block (≈40% width) with
  the Read row under both; Writers / Publication fact blocks hidden
  (Credits tab and status badge carry them); stat row stays the 2×2 grid the issue page uses (a horizontal
  strip was tried in #1249 and reverted); the issue list comes _before_
  the metadata tabs (`max-sm:order-last` on `SeriesTabs`); the Issues
  panel is one sticky row `Issues · N … [🔍][⇅][▦]` with the heading in
  `leading`, pinned once scrolled to; from `sm` up the heading has its
  own row and the input / Sort / cover size / Select cluster is a
  `StickyToolbarRow`. `SeriesTabs`' `scroll-mt` clears the pinned row.
- **Bookmarks**: no separate header — the title rides in the sticky
  bar's leading slot beside search, a Filters sheet (layout toggle,
  sort, series, tags, match mode), View options (the bookmarks' own
  card size, Select)
  and `⋯` (export); the bar is the page's top bar (rule 0, `pageTop`);
  kind pills scroll horizontally. From `sm` up: search · sort · series on the
  left, Select · ▦ · `⋯` on the right. From `sm` up the header keeps the title and
  description and the toolbar is a `StickyToolbarRow` beneath it.
- **Upcoming** (`UpcomingView`): like Bookmarks, the title rides in the
  sticky bar's leading slot (`pageTop`) beside filters (chips + publisher
  in a sheet) and View options (Covers | List, cover size). The My series
  | All releases toggle sits in flow under the bar and scrolls away. From
  `sm` up the page header is in flow and the toggle, chips, publisher,
  layout and cover size share a `StickyToolbarRow`. Week headings never
  pin.
- **Search**, **Browse**, **entity / creator indexes**: description
  hidden, tab strip scrolls, indexes use the scrubber. Search keeps
  its own search box, so its only phone control is the four-squares
  View options sheet, inline in the title row like the saved views.

## iPhone Duo (foldable)

Apple's foldable reports from about 382 to 951 CSS px wide depending on
pose (cover portrait 382–466, inner portrait ~669, inner landscape ~951,
two-app split ~385), so one device crosses the `md` (48rem) line: folded
or upright it gets this phone layout, unfolded on its side it gets the
desktop sidebar. Treat a fold as a plain resize; there is no fold API to
lean on (Safari's Device Posture / Viewport Segments are flagged previews).
Two of its WebKit quirks are handled in shared code, so pages need nothing:

- **`visualViewport.height` = -33554432** after an unfold and fold, until
  the app restarts. `VisualViewportSync` shadows the getter with a sane
  fallback (`guardVisualViewportHeight`); without it `--visual-height` went
  negative, the desktop rail collapsed, the account footer jumped to the top
  and its menu opened off screen (measured in WebKit, 951×585).
- **A still finger sends touchmoves a few px apart** on the inner screen,
  and WebKit drops the click of a touch whose touchmove was cancelled. The
  Radix scroll lock (react-remove-scroll) cancelled every move on content
  that cannot scroll, so menu items ignored taps. A pnpm patch
  (`patches/`, explained in `pnpm-workspace.yaml`) leaves moves within
  10px alone; `tests/dom/scroll-lock-tap-slop.test.tsx` pins it.

- **The viewport comes back short after a switch to another app**
  (unfolded, landscape): a fresh launch is right, but on return the page
  is laid out in 587px while `100lvh` is 669px, and the 82px shows as a
  blank band above the app. The layout cannot close it (every value the
  page reads is consistent), so `lib/pwa/viewport-resume.ts` changes the
  viewport meta for a moment when an installed app returns with `100svh`
  shorter than `100lvh`, to make WebKit recompute. Appending ", " to the
  content did nothing on the device (three tries, still 587px), so it now
  tries three real changes in turn (`REMEDIES`: `viewport-fit` to `auto`,
  an added `height=device-height`, a fixed width), each put back after
  120ms. `fit` is confirmed on the device (587px back to 669px within
  0.2s) and is applied the moment the app becomes visible, with the
  settled pass as the fallback; Settings → Theme → Copy
  display details carries the check log, which names each remedy tried.

- **The top bar and sidebar scroll away with the content** (opened
  folded, then unfolded): the heights agree, but the layout viewport
  stops following the scroll, and sticky / fixed elements pin to it. The
  sign is `visualViewport.offsetTop` above zero with no keyboard and no
  pinch zoom (651px at scroll 1775 in the capture), with WebKit's own
  `visualViewport.height` reading 0. The same module checks for it on
  visual-viewport scroll and applies the same remedies. Not yet confirmed
  on the device either; log entries carry `visual: [offsetTop, height]`.

The cover screen keeps an 84px status column on the right
(`env(safe-area-inset-right)`; the installed app's viewport is 466px wide
with 382px usable) and a tap there goes to the system. Everything stops at
the side safe areas:

- the shells' content column (`[data-slot="sidebar-inset"]`) takes
  `--safe-right` as a margin, and `--safe-left` below `md`;
- phone bottom sheets, the search sheet and side / top / bottom `Sheet`s
  are inset by both in `globals.css`;
- fixed bars use `--safe-left` / `--safe-right` themselves (tab bar, A–Z
  rail, reader chrome), toasts get them through the Toaster's offsets, and
  popper menus through `safeAreaCollisionPadding`.

A new fixed or full-width surface must do the same. Two more rules a
foldable adds:

- **The layout crosses `md` while the app runs.** State kept for the phone
  layout must not come back stale: `SidebarMobileReset` closes the nav
  sheet on the way out, or it reopened by itself after unfold → fold.
- **Nothing may be sized past its container.** The bookmark tiles' row
  packing had a minimum height that made one wide tile 383px on a 350px
  column and the page scrolled sideways (`packIntoRows` now caps a row at
  the container).

Not done: the reader does not switch to two pages on the unfolded screen
by itself (951×585 fits a spread; "Double page" is still a manual
setting), and its pages run under the cover's status column.

## Testing

`tests/dom/phone-controls-bar.test.tsx` and `tests/dom/az-scrubber.test.tsx`
cover the primitives (jsdom + Testing Library); `tests/library/view-header-phone.test.tsx`
guards the `ViewHeader` split. When adding a page, assert that the
desktop cluster is behind `max-sm:hidden` and the bar is not inside a
`max-sm:hidden` ancestor — the two compositions must never both render.
