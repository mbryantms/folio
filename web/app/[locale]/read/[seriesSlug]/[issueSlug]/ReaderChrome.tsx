"use client";

import { useCallback, useEffect, useMemo, useState } from "react";
import { useRouter } from "next/navigation";
import {
  ArrowLeft,
  Bookmark,
  BookmarkCheck,
  EyeOff,
  ImageIcon,
  LayoutGrid,
  ListOrdered,
  Maximize2,
  Minimize2,
  MoreHorizontal,
  ScanText,
  Settings,
  Square,
  Star,
  StickyNote,
  Type,
} from "lucide-react";
import { useReaderStore } from "@/lib/reader/store";
import { useMe } from "@/lib/api/queries";
import { cn } from "@/lib/utils";
import {
  formatKey,
  readMeKeybinds,
  resolveKeybinds,
  type KeybindAction,
} from "@/lib/reader/keybinds";
import { Kbd } from "@/components/folio/kbd";
import type { Direction } from "@/lib/reader/detect";
import { useFullscreen } from "@/lib/reader/fullscreen";
import { statusTone } from "@/lib/ui/status-tone";
import { usePageMarkerToggle } from "@/lib/markers/use-page-marker-toggle";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuSeparator,
  DropdownMenuTrigger,
} from "@/components/folio/dropdown-menu";
import {
  Popover,
  PopoverContent,
  PopoverTrigger,
} from "@/components/folio/popover";
import {
  Tooltip,
  TooltipContent,
  TooltipProvider,
  TooltipTrigger,
} from "@/components/folio/tooltip";
import { useReaderWakeLock } from "@/lib/reader/use-wake-lock";
import { usePageTextPanel } from "@/lib/reader/page-text";
// Lazy: the settings body (sliders, switches, segmented controls) only
// loads when the popover is first opened or the gear shows intent.
import {
  PageWall,
  ReaderSettings,
  preloadPageWall,
  preloadReaderSettings,
} from "./lazy-chrome";
import { useMarkerDrawer } from "@/lib/reader/marker-drawer";
import { PAGE_WALL_OPENER_ATTR, usePageWall } from "@/lib/reader/page-wall";
import { useIsPhone } from "@/lib/ui/use-is-phone";
import { useMediaQuery } from "@/lib/ui/use-media-query";
import type { PageInfo } from "@/lib/api/types";
import { ReadingProgress } from "./ReadingProgress";
import { BackToPage } from "./BackToPage";
import { EdgeLine } from "./EdgeLine";

const AUTO_HIDE_MS = 4000;
const NO_PAGES: PageInfo[] = [];

/**
 * Top-bar overlay for the reader. Always mounted; visibility is driven by the
 * `chromeVisible` store flag and animated through `data-state`. Auto-hide is
 * paused while a popover is open or an input has focus (`chromePinned`).
 */
export function ReaderChrome({
  seriesId,
  issueId,
  exitUrl,
  onExit: exit,
  totalPages,
  visiblePages,
  progressCurrent,
  progressTotal,
  incognito = false,
  pageUrlVersion = null,
  pages = NO_PAGES,
}: {
  seriesId: string | null;
  /** Issue id is needed for marker mutations / queries fired from the
   *  chrome's bookmark + note + highlight buttons. */
  issueId: string;
  /** URL to navigate to when the user exits the reader — points at the
   * issue detail page. Computed by the parent so chrome doesn't need to
   * know the slug shape. */
  exitUrl: string;
  /** Leaves the reader (the Reader's `exitReader`: back to where reading
   *  started, else `exitUrl`). Omitted: a plain push to `exitUrl`. */
  onExit?: () => void;
  totalPages: number;
  /** Pages currently visible on screen (length 2 in double-page mode when
   * the active group is a pair). When omitted, the chrome falls back to
   * single-index display. */
  visiblePages?: readonly number[];
  /** Current "step" used to drive the reading-progress bar at the
   *  chrome's bottom edge. Page index in single/webtoon, group index in
   *  double-page mode — the parent picks the right one. */
  progressCurrent: number;
  /** Total steps matching `progressCurrent` (totalPages or groups.length). */
  progressTotal: number;
  /** When true, render an "Incognito" chip in the chrome so the user can
   *  see the read isn't being tracked. */
  incognito?: boolean;
  /** Archive-content `?v=` stamp for the page line's and the page wall's
   *  thumbnail URLs (see Reader). */
  pageUrlVersion?: string | null;
  /** Page metadata, for the page wall's spreads. */
  pages?: PageInfo[];
}) {
  useReaderWakeLock();
  // The page wall mounts on first open and stays mounted so its close
  // animation plays; its flag resets when the reader unmounts.
  const pageWallOpen = usePageWall((s) => s.open);
  const [pageWallMounted, setPageWallMounted] = useState(false);
  if (pageWallOpen && !pageWallMounted) setPageWallMounted(true);
  useEffect(() => () => usePageWall.getState().setOpen(false), []);
  const router = useRouter();
  const currentPage = useReaderStore((s) => s.currentPage);
  const direction = useReaderStore((s) => s.direction);
  const chromeVisible = useReaderStore((s) => s.chromeVisible);
  const chromeAutoHide = useReaderStore((s) => s.chromeAutoHide);
  const chromePinned = useReaderStore((s) => s.chromePinned);
  const setChromeVisible = useReaderStore((s) => s.setChromeVisible);
  const setChromePinned = useReaderStore((s) => s.setChromePinned);

  // Keyboard focus inside the header pins auto-hide the same way an
  // open popover does — otherwise the 4s idle timer could collapse
  // the chrome (and `inert` it) while a chrome button held focus,
  // stranding keyboard users on an invisible control.
  const [headerFocused, setHeaderFocused] = useState(false);
  // Same for the page line while it is dragged or focused.
  const [lineHeld, setLineHeld] = useState(false);
  const [browsingPages, setBrowsingPages] = useState(false);
  const pageLine = useReaderStore((s) => s.pageLine);

  useChromeAutoHide({
    enabled: chromeAutoHide,
    visible: chromeVisible,
    pinned: chromePinned || headerFocused || lineHeld || browsingPages,
    setVisible: setChromeVisible,
  });

  // v0.3.44 entrance polish: start in the closed state on first
  // mount and flip to `mounted=true` after the first paint. The
  // header's existing `data-state=closed:-translate-y-full` +
  // 300ms transition then animates the chrome down from above the
  // viewport on reader open. After the first frame this becomes
  // a no-op and `chromeVisible` drives the open/closed flips for
  // idle-hide as before.
  const [mounted, setMounted] = useState(false);
  useEffect(() => {
    const raf = requestAnimationFrame(() => setMounted(true));
    return () => cancelAnimationFrame(raf);
  }, []);

  const onExit = useCallback(() => {
    if (exit) exit();
    else router.push(exitUrl);
  }, [exit, exitUrl, router]);

  const narrow = useNarrowChrome();
  const roomyPhone = useMediaQuery(PAGE_WALL_BUTTON_QUERY);
  // A phone bar has room for a fifth button only beside a plain
  // "Page 14 / 32": the incognito and RTL chips and a spread's page range
  // each need that space, and the wall then opens from the More menu.
  const pageWallInBar =
    !narrow ||
    (roomyPhone &&
      !incognito &&
      direction !== "rtl" &&
      visiblePages?.length !== 2);

  return (
    <TooltipProvider delayDuration={250}>
      <header
        data-state={mounted && chromeVisible ? "open" : "closed"}
        data-testid="reader-chrome"
        // Safe-area insets keep the interactive content clear of the
        // iOS status bar / Dynamic Island when the app is launched
        // in standalone mode (status bar style: black-translucent,
        // which paints content under the bar). Same `--safe-*` CSS
        // variables MainShell + AdminShell use in `globals.css`;
        // horizontal insets matter in landscape on notched iPhones
        // and on iPads with rounded corners. Background still
        // extends to the very top edge so the chrome looks
        // continuous behind the status bar.
        className="standalone:bg-neutral-950 standalone:backdrop-blur-none fixed inset-x-0 top-0 z-30 flex items-center gap-2 border-b border-neutral-800/80 bg-neutral-950/85 pt-[max(0.5rem,var(--safe-top))] pr-[max(0.75rem,var(--safe-right))] pb-2 pl-[max(0.75rem,var(--safe-left))] text-sm text-neutral-100 backdrop-blur transition-transform duration-300 ease-out data-[state=closed]:pointer-events-none data-[state=closed]:-translate-y-full motion-reduce:transition-none"
        aria-hidden={mounted && chromeVisible ? undefined : true}
        // `inert` removes the hidden chrome's buttons from the tab
        // order — aria-hidden alone left 6+ focusable ghost controls
        // behind the translate (WCAG 4.1.2).
        inert={mounted && chromeVisible ? undefined : true}
        onFocusCapture={() => setHeaderFocused(true)}
        onBlurCapture={(e) => {
          if (!e.currentTarget.contains(e.relatedTarget as Node | null)) {
            setHeaderFocused(false);
          }
        }}
      >
        <Tooltip>
          <TooltipTrigger asChild>
            <button
              type="button"
              onClick={onExit}
              aria-label="Exit reader"
              className="folio-tap focus-visible:ring-ring inline-flex h-9 w-9 items-center justify-center rounded-md text-neutral-100 transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4"
            >
              <ArrowLeft />
            </button>
          </TooltipTrigger>
          <TooltipContent side="bottom">
            Exit reader
            <ChromeShortcut action="quitReader" />
          </TooltipContent>
        </Tooltip>

        <PageJumpDisplay
          currentPage={currentPage}
          totalPages={totalPages}
          direction={direction}
          visiblePages={visiblePages}
          onPin={setChromePinned}
        />

        {incognito && (
          <span
            className={`ml-1 inline-flex shrink-0 items-center gap-1 rounded-full border px-2 py-0.5 text-xs font-medium tracking-wider uppercase sm:ml-2 ${statusTone("warning")}`}
            aria-label="Reading in incognito mode — progress and activity will not be saved"
          >
            <EyeOff className="size-3" />
            {/* Icon-only on phones: the word doesn't fit next to the page
                counter and seven controls at 390pt. */}
            <span className={narrow ? "sr-only" : undefined}>Incognito</span>
          </span>
        )}

        {/* Phones (< 640px): bookmark, favourite and settings stay in the
            bar; marker tools, page text, the markers list and fullscreen
            collapse into one "More" menu. Seven 36px buttons plus the page
            counter overflowed a 390pt iPhone and wrapped the counter onto
            three lines. The row's gap is 4px, so each button's touch area
            (`folio-tap`) reaches 2px into it, not the default 4px:
            neighbours meet in the middle of the gap. */}
        <span className="ml-auto flex shrink-0 items-center gap-1 [--folio-tap-x:2px]">
          <BookmarkToggleButton issueId={issueId} pageIndex={currentPage} />
          <FavoriteToggleButton issueId={issueId} pageIndex={currentPage} />
          {pageWallInBar ? <PageWallButton /> : null}
          {narrow ? (
            <MoreMenuButton
              pageIndex={currentPage}
              withPageWall={!pageWallInBar}
            />
          ) : (
            <>
              <MarkerMenuButton issueId={issueId} pageIndex={currentPage} />
              <PageTextButton />
              <MarkerDrawerButton />
            </>
          )}
          <SettingsButton seriesId={seriesId} onPinChange={setChromePinned} />
          {narrow ? null : <FullscreenButton />}
        </span>
        {/* The page line shows progress too, so this is its stand-in. */}
        {pageLine === "off" ? (
          <ReadingProgress current={progressCurrent} total={progressTotal} />
        ) : null}
      </header>
      <BackToPage hidden={browsingPages} />
      {pageLine === "off" ? null : (
        <EdgeLine
          issueId={issueId}
          totalPages={totalPages}
          visiblePages={visiblePages ?? [currentPage]}
          direction={direction}
          urlVersion={pageUrlVersion}
          onHold={setLineHeld}
          onBrowsing={setBrowsingPages}
        />
      )}
      {pageWallMounted ? (
        <PageWall
          issueId={issueId}
          totalPages={totalPages}
          visiblePages={visiblePages ?? [currentPage]}
          direction={direction}
          pages={pages}
          urlVersion={pageUrlVersion}
        />
      ) : null}
    </TooltipProvider>
  );
}

/**
 * Click-to-jump page indicator. Reads as static text by default; click
 * (or focus + Enter) toggles a number input. Submit or blur jumps; Escape
 * cancels. Pins the chrome while editing so the auto-hide timer doesn't
 * yank the input out from under the caret.
 */
function PageJumpDisplay({
  currentPage,
  totalPages,
  direction,
  visiblePages,
  onPin,
}: {
  currentPage: number;
  totalPages: number;
  direction: Direction;
  visiblePages?: readonly number[];
  onPin: (pinned: boolean) => void;
}) {
  const setPage = useReaderStore((s) => s.setPage);
  const [editing, setEditing] = useState(false);
  const [draft, setDraft] = useState("");

  // One source for the visible text and the accessible name. axe-core
  // 4.14 enables `label-content-name-mismatch` (WCAG 2.5.3 Label in
  // Name) by default: every word shown inside the control must appear
  // as a contiguous run in its name, so "Page 2 of 3" against a visible
  // "Page 2 / 3" fails (the "of" splits the run). The name therefore
  // repeats the on-screen form and appends the hint.
  const isPair = visiblePages !== undefined && visiblePages.length === 2;
  const visibleLabel = isPair
    ? `Pages ${visiblePages![0]! + 1}–${visiblePages![1]! + 1} / ${totalPages}`
    : `Page ${currentPage + 1} / ${totalPages}`;
  const label = `${visibleLabel}; click to jump`;

  const beginEdit = () => {
    setDraft(String(currentPage + 1));
    setEditing(true);
    onPin(true);
  };
  const commit = () => {
    const n = Number.parseInt(draft, 10);
    if (Number.isFinite(n)) {
      const clamped = Math.max(1, Math.min(totalPages, n));
      setPage(clamped - 1);
    }
    setEditing(false);
    onPin(false);
  };
  const cancel = () => {
    setEditing(false);
    onPin(false);
  };

  // Beside the control, not inside the button: a visible "RTL" in the
  // button's subtree would have to be part of its accessible name (same
  // Label in Name rule as above). Also keeps the badge up while editing.
  const rtlBadge =
    direction === "rtl" ? (
      <span className="ml-2 rounded border border-neutral-700 px-1 text-xs tracking-wider text-neutral-400 uppercase">
        RTL
      </span>
    ) : null;

  if (editing) {
    return (
      <>
        <span className="ml-1 flex shrink-0 items-center gap-1 whitespace-nowrap text-neutral-400">
          Page
          <input
            type="number"
            min={1}
            max={totalPages}
            step={1}
            // Inline editor opened by the page-counter button: focus moves
            // into the field the user just asked for.
            // eslint-disable-next-line jsx-a11y/no-autofocus
            autoFocus
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            onBlur={commit}
            onKeyDown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                commit();
              } else if (e.key === "Escape") {
                e.preventDefault();
                cancel();
              } else {
                // Don't bubble — the reader's keyboard handler would catch
                // ArrowLeft/Right and move pages while you're typing.
                e.stopPropagation();
              }
            }}
            onFocus={(e) => e.currentTarget.select()}
            className="focus:ring-ring w-14 [appearance:textfield] rounded border border-neutral-700 bg-neutral-900 px-2 py-0.5 text-neutral-200 focus:ring-1 focus:outline-none [&::-webkit-inner-spin-button]:appearance-none [&::-webkit-outer-spin-button]:appearance-none"
            aria-label={`Jump to page (1–${totalPages})`}
          />
          <span className="text-neutral-400">/</span> {totalPages}
        </span>
        {rtlBadge}
      </>
    );
  }

  return (
    <>
      <button
        type="button"
        onClick={beginEdit}
        className="folio-tap focus-visible:ring-ring ml-1 shrink-0 cursor-text rounded px-1 whitespace-nowrap text-neutral-200 tabular-nums transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none"
        aria-label={label}
      >
        {isPair ? (
          <>
            Pages {visiblePages![0]! + 1}
            <span className="text-neutral-400">–</span>
            {visiblePages![1]! + 1} <span className="text-neutral-400">/</span>{" "}
            {totalPages}
          </>
        ) : (
          <>
            Page {currentPage + 1} <span className="text-neutral-400">/</span>{" "}
            {totalPages}
          </>
        )}
      </button>
      {rtlBadge}
    </>
  );
}

/** Toggle a page-level bookmark on the current page. Reads the
 *  per-issue marker list once and looks for a `kind='bookmark'` row
 *  on `pageIndex` with no region — when present, the click deletes
 *  it; when absent, a new whole-page bookmark is created. */
function BookmarkToggleButton({
  issueId,
  pageIndex,
}: {
  issueId: string;
  pageIndex: number;
}) {
  // Shared toggle hook (also drives the `b` keybind in Reader.tsx).
  const { existing, toggle } = usePageMarkerToggle(
    issueId,
    pageIndex,
    "bookmark",
    { silentCreate: true },
  );
  return (
    <ChromeIconButton
      label={existing ? "Remove bookmark" : "Bookmark this page"}
      icon={existing ? <BookmarkCheck /> : <Bookmark />}
      onClick={() => toggle({ removed: "Bookmark removed" })}
      active={!!existing}
      shortcut="bookmarkPage"
    />
  );
}

/** Star toggle for the current page. As of v0.3.44, favorites are
 *  their own marker kind — fully decoupled from bookmarks. The button
 *  toggles a `kind='favorite'` row at the current `(issue, page)`
 *  pair; no side effect on any existing bookmark. The legacy
 *  `is_favorite` flag is still respected by `MarkerEditor` for
 *  starring individual highlights, but the chrome's page-level
 *  control is purely kind-based now. */
function FavoriteToggleButton({
  issueId,
  pageIndex,
}: {
  issueId: string;
  pageIndex: number;
}) {
  // Shared toggle hook (also drives the `s` keybind in Reader.tsx).
  const { existing, toggle } = usePageMarkerToggle(
    issueId,
    pageIndex,
    "favorite",
    { silentCreate: true },
  );
  const starred = !!existing;
  return (
    <ChromeIconButton
      label={starred ? "Unstar this page" : "Favorite this page"}
      icon={<Star className={starred ? "fill-current" : undefined} />}
      onClick={() => toggle({ removed: "Star removed" })}
      active={starred}
      shortcut="favoritePage"
    />
  );
}

/** Dropdown that hosts add-note + highlight modes. Clicking "Add note"
 *  drops a `PendingMarker` of kind `note` (page-level) straight onto
 *  the store so the editor sheet opens without requiring a region
 *  drag. Highlight modes flip the marker overlay into the matching
 *  `select-*` mode and rely on the overlay's drag handler to push a
 *  pending marker on release. */
function MarkerMenuButton({
  issueId,
  pageIndex,
}: {
  issueId: string;
  pageIndex: number;
}) {
  void issueId; // future: per-issue analytics
  const setChromePinned = useReaderStore((s) => s.setChromePinned);

  return (
    <DropdownMenu onOpenChange={setChromePinned}>
      <Tooltip>
        <TooltipTrigger asChild>
          <DropdownMenuTrigger asChild>
            <button
              type="button"
              aria-label="Marker tools"
              className="folio-tap focus-visible:ring-ring data-[state=open]:bg-accent/25 data-[state=open]:text-accent inline-flex h-9 w-9 items-center justify-center rounded-md text-neutral-100 transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4"
            >
              <StickyNote />
            </button>
          </DropdownMenuTrigger>
        </TooltipTrigger>
        <TooltipContent side="bottom">Markers</TooltipContent>
      </Tooltip>
      <DropdownMenuContent align="end" sideOffset={8} className="min-w-[18rem]">
        <MarkerMenuItems pageIndex={pageIndex} />
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/** The marker-creation entries, shared by the wide bar's Markers menu and
 *  the phone "More" menu. */
function MarkerMenuItems({ pageIndex }: { pageIndex: number }) {
  const beginMarkerEdit = useReaderStore((s) => s.beginMarkerEdit);
  const setMarkerMode = useReaderStore((s) => s.setMarkerMode);

  function openNote() {
    beginMarkerEdit({
      kind: "note",
      page_index: pageIndex,
      region: null,
      selection: null,
      body: "",
      is_favorite: false,
      tags: [],
    });
  }
  function startHighlight(
    mode: "select-rect" | "select-text" | "select-image",
  ) {
    setMarkerMode(mode);
  }

  return (
    <>
      <DropdownMenuItem onSelect={openNote} className="flex-col items-start">
        <span className="flex w-full items-center font-medium">
          <StickyNote className="mr-2 size-4" /> Add note
          <ChromeShortcut action="addNote" className="ml-auto pl-3" />
        </span>
        <span className="text-muted-foreground ml-6 text-xs">
          Page-level markdown note. Optional panel selection.
        </span>
      </DropdownMenuItem>
      <DropdownMenuSeparator />
      <DropdownMenuItem
        onSelect={() => startHighlight("select-rect")}
        className="flex-col items-start"
      >
        <span className="flex w-full items-center font-medium">
          <Square className="mr-2 size-4" /> Highlight a region
          <ChromeShortcut action="startHighlight" className="ml-auto pl-3" />
        </span>
        <span className="text-muted-foreground ml-6 text-xs">
          Drag a rectangle. Saves just the box — fastest.
        </span>
      </DropdownMenuItem>
      <DropdownMenuItem
        onSelect={() => startHighlight("select-text")}
        className="flex-col items-start"
      >
        <span className="flex w-full items-center font-medium">
          <Type className="mr-2 size-4" /> Highlight + capture text
          <ChromeShortcut action="captureText" className="ml-auto pl-3" />
        </span>
        <span className="text-muted-foreground ml-6 text-xs">
          Tap a speech bubble, or drag a box. Runs OCR so the text shows up in
          search.
        </span>
      </DropdownMenuItem>
      <DropdownMenuItem
        onSelect={() => startHighlight("select-image")}
        className="flex-col items-start"
      >
        <span className="flex w-full items-center font-medium">
          <ImageIcon className="mr-2 size-4" /> Highlight + image hash
        </span>
        <span className="text-muted-foreground ml-6 text-xs">
          Same as &ldquo;Highlight a region&rdquo; plus a fingerprint of the
          cropped pixels — reserved for a future &ldquo;find this panel&rdquo;
          lookup.
        </span>
      </DropdownMenuItem>
    </>
  );
}

/** Phone-width overflow menu: everything that doesn't fit beside the page
 *  counter at 390pt. Pins the chrome while open, like the other menus. */
function MoreMenuButton({
  pageIndex,
  withPageWall,
}: {
  pageIndex: number;
  /** The bar has no room for the page-wall button; list it here. */
  withPageWall: boolean;
}) {
  const setPageWallOpen = usePageWall((s) => s.setOpen);
  const setChromePinned = useReaderStore((s) => s.setChromePinned);
  const pageTextOpen = usePageTextPanel((s) => s.open);
  const togglePageText = usePageTextPanel((s) => s.toggle);
  const drawerOpen = useMarkerDrawer((s) => s.open);
  const toggleDrawer = useMarkerDrawer((s) => s.toggle);
  const fullscreen = useFullscreen();
  return (
    <DropdownMenu onOpenChange={setChromePinned}>
      <Tooltip>
        <TooltipTrigger asChild>
          <DropdownMenuTrigger asChild>
            <button
              type="button"
              aria-label="More reader tools"
              {...(withPageWall ? { [PAGE_WALL_OPENER_ATTR]: "" } : {})}
              className="folio-tap focus-visible:ring-ring data-[state=open]:bg-accent/25 data-[state=open]:text-accent inline-flex h-9 w-9 items-center justify-center rounded-md text-neutral-100 transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4"
            >
              <MoreHorizontal />
            </button>
          </DropdownMenuTrigger>
        </TooltipTrigger>
        <TooltipContent side="bottom">More</TooltipContent>
      </Tooltip>
      <DropdownMenuContent align="end" sideOffset={8} className="min-w-[18rem]">
        {withPageWall ? (
          <>
            <DropdownMenuItem onSelect={() => setPageWallOpen(true)}>
              <LayoutGrid className="size-4" />
              All pages
            </DropdownMenuItem>
            <DropdownMenuSeparator />
          </>
        ) : null}
        <MarkerMenuItems pageIndex={pageIndex} />
        <DropdownMenuSeparator />
        <DropdownMenuItem onSelect={togglePageText}>
          <ScanText className="size-4" />
          {pageTextOpen ? "Hide page text" : "Show page text"}
        </DropdownMenuItem>
        <DropdownMenuItem onSelect={toggleDrawer}>
          <ListOrdered className="size-4" />
          {drawerOpen ? "Hide markers list" : "Show markers in this issue"}
        </DropdownMenuItem>
        {fullscreen.supported ? (
          <DropdownMenuItem onSelect={fullscreen.toggle}>
            {fullscreen.isFullscreen ? (
              <Minimize2 className="size-4" />
            ) : (
              <Maximize2 className="size-4" />
            )}
            {fullscreen.isFullscreen ? "Exit fullscreen" : "Enter fullscreen"}
          </DropdownMenuItem>
        ) : null}
      </DropdownMenuContent>
    </DropdownMenu>
  );
}

/** The signed-in user's reader keymap (overrides over defaults), so the
 *  hints below show the key that actually fires — a remapped `b` reads
 *  as its new key. */
function useReaderBindings(): Record<KeybindAction, string> {
  const me = useMe();
  const overrides = readMeKeybinds(me);
  return useMemo(() => resolveKeybinds(overrides), [overrides]);
}

/** The bound key for a reader action, as a keycap in a tooltip (or a
 *  menu row). Nothing when the action is unbound. */
function ChromeShortcut({
  action,
  className,
}: {
  action: KeybindAction;
  className?: string;
}) {
  const spec = useReaderBindings()[action];
  if (!spec) return null;
  return (
    <Kbd size="md" className={cn("ml-1 min-w-5 px-1 py-0", className)}>
      {formatKey(spec)}
    </Kbd>
  );
}

/** True below Tailwind's `sm` breakpoint (phones). SSR renders the wide
 *  bar; the swap happens on hydration. Shared with toasts and the grid
 *  controls via `useIsPhone`. */
const useNarrowChrome = useIsPhone;

/** Narrowest viewport whose phone bar fits the page-wall button. */
const PAGE_WALL_BUTTON_QUERY = "(min-width: 390px)";

function preloadPageWallOnIntent() {
  void preloadPageWall();
}

/** Opens the page wall: every page of the issue as a grid. */
function PageWallButton() {
  const setOpen = usePageWall((s) => s.setOpen);
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        <button
          type="button"
          onClick={() => setOpen(true)}
          aria-label="All pages"
          aria-haspopup="dialog"
          {...{ [PAGE_WALL_OPENER_ATTR]: "" }}
          // Warm the lazy chunk on intent, like the settings gear.
          onPointerEnter={preloadPageWallOnIntent}
          onFocus={preloadPageWallOnIntent}
          onPointerDown={preloadPageWallOnIntent}
          className="folio-tap focus-visible:ring-ring inline-flex h-9 w-9 items-center justify-center rounded-md text-neutral-100 transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4"
        >
          <LayoutGrid />
        </button>
      </TooltipTrigger>
      <TooltipContent side="bottom">
        All pages
        <ChromeShortcut action="togglePageStrip" />
      </TooltipContent>
    </Tooltip>
  );
}

function ChromeIconButton({
  label,
  icon,
  onClick,
  active,
  shortcut,
}: {
  label: string;
  icon: React.ReactNode;
  onClick: () => void;
  /** Reader keybind that does the same thing; its (possibly remapped)
   *  key shows in the tooltip. */
  shortcut?: KeybindAction;
  /** When true, the button paints the accent color to signal an
   *  already-engaged state (e.g. page is currently bookmarked). */
  active?: boolean;
}) {
  return (
    <Tooltip>
      <TooltipTrigger asChild>
        {/* Plain <button> instead of shadcn Button so the ghost variant's
         * `hover:bg-accent hover:text-accent-foreground` can't out-resolve
         * our hover styles via tailwind-merge. White wash + white icon
         * stays readable on any dark backdrop. */}
        <button
          type="button"
          onClick={onClick}
          aria-label={label}
          aria-pressed={active}
          className={
            "folio-tap focus-visible:ring-ring inline-flex h-9 w-9 items-center justify-center rounded-md transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4 " +
            (active ? "text-amber-300" : "text-neutral-100")
          }
        >
          {icon}
        </button>
      </TooltipTrigger>
      <TooltipContent side="bottom">
        {label}
        {shortcut ? <ChromeShortcut action={shortcut} /> : null}
      </TooltipContent>
    </Tooltip>
  );
}

/** Opens the page-text panel (WP-4.8) — the visible page's OCR text in
 *  reading order, for screen readers and hard-to-read lettering. */
function PageTextButton() {
  const open = usePageTextPanel((s) => s.open);
  const toggle = usePageTextPanel((s) => s.toggle);
  return (
    <ChromeIconButton
      label={open ? "Hide page text" : "Show page text"}
      icon={<ScanText />}
      onClick={toggle}
      active={open}
      shortcut="togglePageText"
    />
  );
}

function preloadSettingsOnIntent() {
  void preloadReaderSettings();
}

/** Opens the marker drawer (WP-5.2) — this issue's markers in page
 *  order, each jumping to its page. */
function MarkerDrawerButton() {
  const open = useMarkerDrawer((s) => s.open);
  const toggle = useMarkerDrawer((s) => s.toggle);
  return (
    <ChromeIconButton
      label={open ? "Hide markers list" : "Show markers in this issue"}
      icon={<ListOrdered />}
      onClick={toggle}
      active={open}
      shortcut="toggleMarkerDrawer"
    />
  );
}

function SettingsButton({
  seriesId,
  onPinChange,
}: {
  seriesId: string | null;
  onPinChange: (pinned: boolean) => void;
}) {
  return (
    <Popover onOpenChange={onPinChange}>
      <Tooltip>
        <TooltipTrigger asChild>
          <PopoverTrigger asChild>
            <button
              type="button"
              aria-label="Reader settings"
              // Warm the lazy settings chunk on intent so the popover
              // body is usually ready by the time it opens.
              onPointerEnter={preloadSettingsOnIntent}
              onFocus={preloadSettingsOnIntent}
              onPointerDown={preloadSettingsOnIntent}
              className="folio-tap focus-visible:ring-ring data-[state=open]:bg-accent/25 data-[state=open]:text-accent inline-flex h-9 w-9 items-center justify-center rounded-md text-neutral-100 transition-colors hover:bg-white/15 hover:text-white focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4"
            >
              <Settings />
            </button>
          </PopoverTrigger>
        </TooltipTrigger>
        <TooltipContent side="bottom">Reader settings</TooltipContent>
      </Tooltip>
      <PopoverContent
        align="end"
        sideOffset={8}
        // 20rem, but never wider than the room Radix has inside the
        // safe-area collision padding: on a 320px phone a fixed w-80
        // overran the screen edge.
        className="w-[min(20rem,var(--radix-popover-content-available-width))] origin-top-right border-neutral-800 bg-neutral-950/95 text-neutral-100 transition-[opacity,transform] duration-150 ease-out data-[state=closed]:scale-95 data-[state=closed]:opacity-0 data-[state=open]:scale-100 data-[state=open]:opacity-100 motion-reduce:transition-none"
      >
        <ReaderSettings seriesId={seriesId} />
      </PopoverContent>
    </Popover>
  );
}

function FullscreenButton() {
  const { isFullscreen, supported, toggle } = useFullscreen();
  // Hide where element fullscreen isn't available (iPhone Safari) — the
  // button used to render and silently no-op (audit C11). A2HS is the
  // platform path to a chrome-free reader there.
  if (!supported) return null;
  return (
    <ChromeIconButton
      label={isFullscreen ? "Exit fullscreen" : "Enter fullscreen"}
      icon={isFullscreen ? <Minimize2 /> : <Maximize2 />}
      onClick={toggle}
    />
  );
}

/**
 * Auto-hide chrome after a period of input idle. Resets on any
 * pointer/keyboard/touch event on the document. Pauses while pinned (an open
 * popover or focused input) and never runs while disabled.
 */
function useChromeAutoHide({
  enabled,
  visible,
  pinned,
  setVisible,
}: {
  enabled: boolean;
  visible: boolean;
  pinned: boolean;
  setVisible: (v: boolean) => void;
}) {
  useEffect(() => {
    if (!enabled || !visible || pinned) return;
    if (typeof document === "undefined") return;
    let timer: ReturnType<typeof setTimeout> | null = null;
    const arm = () => {
      if (timer) clearTimeout(timer);
      timer = setTimeout(() => setVisible(false), AUTO_HIDE_MS);
    };
    arm();
    document.addEventListener("pointermove", arm, { passive: true });
    document.addEventListener("keydown", arm);
    document.addEventListener("touchstart", arm, { passive: true });
    return () => {
      if (timer) clearTimeout(timer);
      document.removeEventListener("pointermove", arm);
      document.removeEventListener("keydown", arm);
      document.removeEventListener("touchstart", arm);
    };
  }, [enabled, visible, pinned, setVisible]);
}
