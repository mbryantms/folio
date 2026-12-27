"use client";

/**
 * Pieces shared by the two page navigators, the strip (`PageStrip`) and
 * the page wall (`PageWall`): marker dots and the per-page spread-mode
 * pill. Both navigators are lazy chunks, so this never reaches the
 * reader's first load.
 */
import { useCallback, useMemo } from "react";

import { useSetIssuePageOverrides } from "@/lib/api/mutations";
import { useIssueMarkers } from "@/lib/api/queries";
import type { MarkerKind } from "@/lib/api/types";
import {
  nextPageSpreadMode,
  pageSpreadMode,
  withPageSpreadMode,
  type PageSpreadMode,
  type SpreadOverrides,
} from "@/lib/reader/spreads";
import { useReaderStore } from "@/lib/reader/store";

/** "favorite" is a star flag on any kind, not a kind itself — but for
 *  the dot palette we treat it as a synthetic dot so users still see a
 *  red marker for starred pages. */
export type DotKind = MarkerKind | "favorite";

/** Color tokens per marker kind for the per-thumbnail dot. Matches
 *  the overlay's stroke palette so the same visual ID carries across
 *  the page strip and the in-page rect. */
const KIND_DOT_BG: Record<DotKind, string> = {
  bookmark: "bg-amber-500",
  note: "bg-blue-500",
  favorite: "bg-red-500",
  highlight: "bg-yellow-500",
};
/** Render order so kinds always stack the same way regardless of
 *  insertion order. Bookmarks first (most common), highlights last. */
export const KIND_DISPLAY_ORDER: readonly DotKind[] = [
  "bookmark",
  "note",
  "favorite",
  "highlight",
];

/** Marker kinds per page index, for the dots. Empty while the user has
 *  marker overlays hidden. */
export function useMarkerKindsByPage(
  issueId: string,
): Map<number, Set<DotKind>> {
  // Marker dots per page — one set of kinds per page index. Empty
  // when the user has no markers on this issue yet. Same TanStack
  // Query cache the reader overlay reads from, so the strip refreshes
  // in lockstep with the overlay.
  const issueMarkers = useIssueMarkers(issueId);
  // When the user has hidden marker overlays globally, the strip
  // suppresses its dots too — otherwise a "clean read" mode would
  // still leak marker presence through the bottom rail.
  const markersHidden = useReaderStore((s) => s.markersHidden);
  return useMemo(() => {
    const m = new Map<number, Set<DotKind>>();
    if (markersHidden) return m;
    for (const marker of issueMarkers.data?.items ?? []) {
      const set = m.get(marker.page_index) ?? new Set<DotKind>();
      set.add(marker.kind);
      // Stars draw a red pip on top of whatever kind dot already exists
      // so users can spot favorited pages at a glance.
      if (marker.is_favorite) set.add("favorite");
      m.set(marker.page_index, set);
    }
    return m;
  }, [issueMarkers.data, markersHidden]);
}

/** Steps a page's manual spread mode (auto → spread → single) and saves it. */
export function useCycleSpreadMode(
  issueId: string,
  spreadOverrides: SpreadOverrides | null,
): (page: number) => void {
  const setOverrides = useSetIssuePageOverrides(issueId);
  return useCallback(
    (page: number) => {
      const next = nextPageSpreadMode(pageSpreadMode(spreadOverrides, page));
      setOverrides.mutate(withPageSpreadMode(spreadOverrides, page, next));
    },
    [spreadOverrides, setOverrides],
  );
}

const SPREAD_MODE_LABEL: Record<PageSpreadMode, string> = {
  auto: "Auto",
  spread: "Spread",
  single: "Single",
};

const SPREAD_MODE_DESCRIPTION: Record<PageSpreadMode, string> = {
  auto: "automatic pairing",
  spread: "forced spread (shown alone)",
  single: "forced single page (pairs with a neighbour)",
};

/**
 * WP-4.3 affordance (page strip and page wall): a small pill over a thumbnail's bottom-left
 * corner that cycles the page's manual spread mode
 * (auto → spread → single → auto). Double-page view only.
 *
 * Shown on overridden pages, on the pages currently on screen, and on
 * every page when the primary pointer is coarse (touch has no hover to
 * reveal it with); otherwise revealed on hover or focus. Tab stops are
 * the overridden and on-screen pages' pills plus the pill of whichever
 * thumb holds focus — so every page's pairing is one Tab away from its
 * thumb without the strip doubling its tab order (audit N-R11). The
 * `aria-label` carries the current and the next state.
 *
 * `folio-tap` gives touch the standard 44px tap area (phone-layout rule
 * 9) without growing the pill. That area reaches ~13px past the pill
 * into the thumb's lower-left corner — a visible control claiming the
 * space next to it, on a 96×164px thumb that stays easy to hit
 * elsewhere; the alternative, a 20px-tall target, fails the rule.
 */
export function SpreadModeToggle({
  page,
  mode,
  active,
  focused,
  coarsePointer,
  onCycle,
  className = "",
}: {
  page: number;
  mode: PageSpreadMode;
  active: boolean;
  /** The page's thumb or pill holds keyboard focus. */
  focused: boolean;
  /** Primary pointer is coarse (touch): always show the pill. */
  coarsePointer: boolean;
  onCycle: (page: number) => void;
  className?: string;
}) {
  const next = nextPageSpreadMode(mode);
  const overridden = mode !== "auto";
  const shown = overridden || active || coarsePointer;
  const tabbable = overridden || active || focused;
  return (
    <button
      type="button"
      tabIndex={tabbable ? 0 : -1}
      onClick={(e) => {
        e.stopPropagation();
        onCycle(page);
      }}
      aria-label={`Page ${page + 1} pairing: ${SPREAD_MODE_DESCRIPTION[mode]}. Change to ${SPREAD_MODE_DESCRIPTION[next]}.`}
      title={`Pairing: ${SPREAD_MODE_DESCRIPTION[mode]} — click for ${SPREAD_MODE_LABEL[next].toLowerCase()}`}
      data-spread-mode={mode}
      className={`folio-tap focus-visible:ring-accent absolute bottom-7 left-1 z-20 rounded-md px-1.5 py-0.5 text-xs leading-none font-medium ring-1 transition-opacity duration-150 focus-visible:opacity-100 focus-visible:ring-2 focus-visible:outline-none motion-reduce:transition-none ${
        mode === "auto"
          ? "bg-neutral-950/80 text-neutral-300 ring-neutral-700"
          : "bg-accent text-accent-foreground ring-accent"
      } ${
        shown
          ? "opacity-100"
          : "opacity-0 group-focus-within/thumb:opacity-100 group-hover/thumb:opacity-100"
      } ${className}`}
    >
      {SPREAD_MODE_LABEL[mode]}
    </button>
  );
}

/** Tiny color-coded dots in the bottom-right of a page thumbnail
 *  signaling that the user has at least one marker of each kind on
 *  that page. Renders nothing when the set is empty. */
export function MarkerDots({ kinds }: { kinds: Set<DotKind> | undefined }) {
  if (!kinds || kinds.size === 0) return null;
  return (
    <span
      aria-hidden="true"
      className="pointer-events-none absolute right-1 bottom-1 flex items-center gap-0.5"
    >
      {KIND_DISPLAY_ORDER.filter((k) => kinds.has(k)).map((k) => (
        <span
          key={k}
          className={`block h-1.5 w-1.5 rounded-full ring-1 ring-black/30 ${KIND_DOT_BG[k]}`}
        />
      ))}
    </span>
  );
}
