"use client";

import * as React from "react";

import { RetryingImg } from "@/components/RetryingImg";
import { FilterPill } from "@/components/folio/filter-pill";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import { useIssueMarkers } from "@/lib/api/queries";
import type { PageInfo } from "@/lib/api/types";
import { primaryPointerIsCoarse } from "@/lib/reader/coarse-pointer";
import type { Direction } from "@/lib/reader/detect";
import { isJump, useJumpBack } from "@/lib/reader/jump-back";
import { PAGE_WALL_OPENER_ATTR, usePageWall } from "@/lib/reader/page-wall";
import {
  PAGE_WALL_FILTERS,
  pageWallKeyTarget,
  pageWallSets,
  pageWallTileSize,
  type PageWallFilter,
} from "@/lib/reader/page-wall-grid";
import { isEffectiveSpread, pageSpreadMode } from "@/lib/reader/spreads";
import { useReaderStore } from "@/lib/reader/store";
import { useSpreadOverrides } from "@/lib/reader/use-spread-overrides";
import { withContentVersion } from "@/lib/urls";
import { cn } from "@/lib/utils";

import {
  KIND_DISPLAY_ORDER,
  MarkerDots,
  SpreadModeToggle,
  useCycleSpreadMode,
  useMarkerKindsByPage,
} from "./PageThumbParts";

interface PageWallProps {
  issueId: string;
  totalPages: number;
  /** Pages on screen: one, or both halves of an open spread. */
  visiblePages: readonly number[];
  direction: Direction;
  pages: PageInfo[];
  /** Archive-content `?v=` stamp for thumb URLs (see Reader). */
  urlVersion: string | null;
}

/**
 * Page wall: every page of the issue as a full-screen grid over the
 * reader, opened from the chrome's "All pages" button or with `m`. Choosing a page
 * goes there and closes the wall; Esc or the close button goes back to
 * the page that was open.
 *
 * Modal, so the reader's own shortcuts are off while it is up
 * (`use-keymap.ts` checks its open flag). The chrome is pinned meanwhile:
 * otherwise its idle timer would hide the button focus returns to.
 */
export function PageWall(props: PageWallProps) {
  const open = usePageWall((s) => s.open);
  const setOpen = usePageWall((s) => s.setOpen);
  const setPage = useReaderStore((s) => s.setPage);
  const setChromePinned = useReaderStore((s) => s.setChromePinned);
  const jumped = React.useRef(false);

  React.useEffect(() => {
    if (!open) return;
    jumped.current = false;
    setChromePinned(true);
    return () => setChromePinned(false);
  }, [open, setChromePinned]);

  const jump = (page: number) => {
    jumped.current = true;
    if (isJump(props.visiblePages, page)) {
      useJumpBack.getState().noteJump(props.visiblePages[0]!, page);
    }
    setPage(page);
    setOpen(false);
  };

  return (
    <Dialog open={open} onOpenChange={setOpen}>
      <DialogContent
        // The reader is dark in every theme; so is what covers it. The
        // theme block also sets the default accent, so the user's own is
        // restated beside it.
        data-theme="dark"
        data-accent={document.documentElement.dataset.accent}
        data-testid="page-wall"
        data-fullscreen=""
        className="flex flex-col gap-0 bg-neutral-950 text-neutral-100 ring-0 [&>[data-slot=dialog-close]]:top-[calc(max(0.75rem,var(--safe-top)))] [&>[data-slot=dialog-close]]:right-[max(0.75rem,var(--safe-right))]"
        onOpenAutoFocus={(e) => {
          // Start on the open page's tile, scrolled to the middle.
          e.preventDefault();
          const tile = (
            e.currentTarget as HTMLElement
          ).querySelector<HTMLElement>('[aria-current="page"]');
          tile?.focus({ preventScroll: true });
          tile?.scrollIntoView({ block: "center" });
        }}
        onCloseAutoFocus={(e) => {
          e.preventDefault();
          // After a jump the reader has the keyboard: focus put back on
          // the chrome would hold it open over the page just chosen.
          if (jumped.current) return;
          document
            .querySelector<HTMLElement>(`[${PAGE_WALL_OPENER_ATTR}]`)
            ?.focus();
        }}
      >
        <PageWallBody {...props} onJump={jump} />
      </DialogContent>
    </Dialog>
  );
}

/** Mounted only while the wall is open, so each opening starts on "All". */
function PageWallBody({
  issueId,
  totalPages,
  visiblePages,
  direction,
  pages,
  urlVersion,
  onJump,
}: PageWallProps & { onJump: (page: number) => void }) {
  const viewMode = useReaderStore((s) => s.viewMode);
  const overrides = useSpreadOverrides(issueId);
  const cycleSpreadMode = useCycleSpreadMode(issueId, overrides);
  const markerKinds = useMarkerKindsByPage(issueId);
  const markers = useIssueMarkers(issueId);
  const coarsePointer = React.useMemo(() => primaryPointerIsCoarse(), []);
  const [filter, setFilter] = React.useState<PageWallFilter>("all");
  const rtl = direction === "rtl";
  const first = visiblePages[0] ?? 0;
  const lastVisible = visiblePages[visiblePages.length - 1] ?? first;

  const sets = React.useMemo(() => {
    const marked = new Set(
      (markers.data?.items ?? []).map((m) => m.page_index),
    );
    return pageWallSets({
      totalPages,
      lastVisible,
      isMarked: (i) => marked.has(i),
      // A page forced single stays listed, so a correction made here can
      // be undone here.
      isSpread: (i) =>
        isEffectiveSpread(pages, i, overrides) ||
        pageSpreadMode(overrides, i) === "single",
    });
  }, [markers.data, totalPages, lastVisible, pages, overrides]);
  const shown = sets[filter];

  // Roving focus: the grid is one tab stop, arrows move inside it. Falls
  // back to the open page, else the first tile, when a filter drops the
  // focused page.
  const [focusedPage, setFocusedPage] = React.useState(first);
  const tabPage = shown.includes(focusedPage)
    ? focusedPage
    : shown.includes(first)
      ? first
      : shown[0];
  const tiles = React.useRef(new Map<number, HTMLButtonElement>());

  const onTileKeyDown = (e: React.KeyboardEvent, page: number) => {
    if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
    const boxes = shown.map(
      (p) =>
        tiles.current.get(p)?.getBoundingClientRect() ?? {
          left: 0,
          top: 0,
          width: 0,
        },
    );
    const next = pageWallKeyTarget(e.key, shown.indexOf(page), boxes, rtl);
    if (next === null) return;
    e.preventDefault();
    const target = tiles.current.get(shown[next]!);
    target?.focus({ preventScroll: true });
    target?.scrollIntoView({ block: "nearest" });
  };

  return (
    <>
      <DialogHeader className="shrink-0 gap-3 border-b border-neutral-800/80 pt-[max(0.75rem,var(--safe-top))] pr-[calc(3.5rem+var(--safe-right))] pb-3 pl-[max(0.75rem,var(--safe-left))] text-left sm:flex-row sm:items-center sm:gap-4">
        <DialogTitle className="flex h-7 items-center text-base">
          All pages
        </DialogTitle>
        <DialogDescription className="sr-only">
          Choose a page to go to it. Arrow keys move between pages.
        </DialogDescription>
        <div
          role="group"
          aria-label="Show pages"
          className="flex flex-wrap items-center gap-2"
        >
          {PAGE_WALL_FILTERS.map(({ id, label }) => (
            <FilterPill
              key={id}
              active={filter === id}
              count={sets[id].length}
              // An empty filter has nothing to show; the active one stays
              // usable so it can never strand focus.
              disabled={sets[id].length === 0 && filter !== id}
              onClick={() => setFilter(id)}
              className="h-7 disabled:pointer-events-none disabled:opacity-50"
            >
              {/* The space separates label and count in the name. */}
              {`${label} `}
            </FilterPill>
          ))}
        </div>
      </DialogHeader>
      <div className="min-h-0 flex-1 overflow-y-auto overscroll-contain pt-4 pr-[max(0.75rem,var(--safe-right))] pb-[calc(1rem+var(--safe-bottom))] pl-[max(0.75rem,var(--safe-left))]">
        {shown.length === 0 ? (
          <p className="py-12 text-center text-sm text-neutral-400">
            No pages match this filter.
          </p>
        ) : (
          <ol
            aria-label="Pages"
            // `dir` makes the grid itself fill from the right in RTL.
            dir={direction}
            className="grid gap-3 sm:gap-4"
            style={{
              gridTemplateColumns: `repeat(auto-fill, minmax(${pageWallTileSize(shown.length)}, 1fr))`,
            }}
          >
            {shown.map((page) => {
              const wide = isEffectiveSpread(pages, page, overrides);
              const here = visiblePages.includes(page);
              const kinds = markerKinds.get(page);
              const kindNames = kinds
                ? KIND_DISPLAY_ORDER.filter((k) => kinds.has(k)).join(", ")
                : "";
              const caption = `${page + 1}${here ? " · here" : ""}`;
              return (
                <li
                  key={page}
                  dir="ltr"
                  onFocus={() => setFocusedPage(page)}
                  className={cn(
                    "group/thumb relative self-start",
                    wide && "col-span-2",
                  )}
                >
                  <button
                    ref={(el) => {
                      if (el) tiles.current.set(page, el);
                      else tiles.current.delete(page);
                    }}
                    type="button"
                    tabIndex={page === tabPage ? 0 : -1}
                    aria-current={here ? "page" : undefined}
                    // Starts with the caption as shown (Label in Name).
                    aria-label={`Page ${caption}${wide ? ", double-page" : ""}${kindNames ? `, marked: ${kindNames}` : ""}`}
                    onClick={() => onJump(page)}
                    onKeyDown={(e) => onTileKeyDown(e, page)}
                    className="group/tile block w-full rounded-lg focus-visible:outline-none"
                  >
                    <span
                      className={cn(
                        "relative block overflow-hidden rounded-lg bg-neutral-900 ring-offset-2 ring-offset-neutral-950 transition-opacity group-focus-visible/tile:ring-2 group-focus-visible/tile:ring-neutral-100 motion-reduce:transition-none",
                        wide ? "aspect-[4/3]" : "aspect-[2/3]",
                        here && "ring-accent ring-2",
                        // Pages behind the open one sit back.
                        page < first &&
                          "opacity-60 group-hover/tile:opacity-100 group-focus-visible/tile:opacity-100",
                      )}
                    >
                      <RetryingImg
                        src={withContentVersion(
                          `/issues/${issueId}/pages/${page}/thumb?variant=strip`,
                          urlVersion,
                        )}
                        alt=""
                        // The browser fetches a tile as it nears the view,
                        // so a long issue does not ask for every page.
                        loading="lazy"
                        decoding="async"
                        className="size-full object-cover"
                      />
                      <MarkerDots kinds={kinds} />
                    </span>
                    <span
                      className={cn(
                        "block py-1 text-center text-xs tabular-nums",
                        here ? "text-neutral-100" : "text-neutral-400",
                      )}
                    >
                      {caption}
                    </span>
                  </button>
                  {viewMode === "double" ? (
                    <SpreadModeToggle
                      page={page}
                      mode={pageSpreadMode(overrides, page)}
                      active={here}
                      focused={page === tabPage}
                      coarsePointer={coarsePointer}
                      onCycle={cycleSpreadMode}
                      // The 24px minimum target (WCAG 2.5.8).
                      className="min-h-6"
                    />
                  ) : null}
                </li>
              );
            })}
          </ol>
        )}
      </div>
    </>
  );
}
