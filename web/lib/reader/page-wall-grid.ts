/**
 * Pure logic behind the reader's page wall (`PageWall.tsx`): every page of
 * the issue as a full-screen grid. Pages are 0-based.
 */

export type PageWallFilter = "all" | "ahead" | "marked" | "spreads";

export const PAGE_WALL_FILTERS: readonly {
  id: PageWallFilter;
  label: string;
}[] = [
  { id: "all", label: "All" },
  // Pages after the open one. Not "Unread": Folio stores how far a read
  // got, not which pages were seen.
  { id: "ahead", label: "Ahead" },
  { id: "marked", label: "Marked" },
  { id: "spreads", label: "Spreads" },
];

/** The pages each filter shows, in reading order. */
export function pageWallSets({
  totalPages,
  lastVisible,
  isMarked,
  isSpread,
}: {
  totalPages: number;
  /** Last page on screen (the second half of an open spread). */
  lastVisible: number;
  isMarked: (page: number) => boolean;
  isSpread: (page: number) => boolean;
}): Record<PageWallFilter, number[]> {
  const all = Array.from({ length: totalPages }, (_, i) => i);
  return {
    all,
    ahead: all.filter((i) => i > lastVisible),
    marked: all.filter(isMarked),
    spreads: all.filter(isSpread),
  };
}

/** Minimum tile width: tiles grow as a filter leaves fewer of them. */
export function pageWallTileSize(count: number): string {
  if (count <= 6) return "clamp(9rem, 24vw, 16rem)";
  if (count <= 16) return "clamp(7.5rem, 17vw, 12rem)";
  return "clamp(6rem, 11vw, 9rem)";
}

/** Where a tile sits, in viewport px. */
export interface TileBox {
  left: number;
  top: number;
  width: number;
}

/**
 * Index of the tile a navigation key moves to, or `null` when the key is
 * not the grid's. Left / Right follow what is on screen (so they flip in
 * RTL); Up / Down pick the tile nearest the current centre in the next
 * row, which copes with double-width spreads. At an edge the move stays
 * where it is.
 */
export function pageWallKeyTarget(
  key: string,
  current: number,
  boxes: readonly TileBox[],
  rtl: boolean,
): number | null {
  const last = boxes.length - 1;
  const from = boxes[current];
  if (!from) return null;
  switch (key) {
    case "ArrowRight":
    case "ArrowLeft": {
      const forward = (key === "ArrowRight") !== rtl;
      return Math.min(last, Math.max(0, current + (forward ? 1 : -1)));
    }
    case "Home":
      return 0;
    case "End":
      return last;
    case "ArrowDown":
    case "ArrowUp": {
      const step = key === "ArrowDown" ? 1 : -1;
      const centre = from.left + from.width / 2;
      let rowTop: number | null = null;
      let best = current;
      let bestDistance = Infinity;
      for (let i = current + step; i >= 0 && i <= last; i += step) {
        const box = boxes[i]!;
        // Sub-pixel layout: tops within a pixel are the same row.
        if (Math.abs(box.top - from.top) <= 1) continue;
        rowTop ??= box.top;
        if (Math.abs(box.top - rowTop) > 1) break;
        const distance = Math.abs(box.left + box.width / 2 - centre);
        if (distance < bestDistance) {
          best = i;
          bestDistance = distance;
        }
      }
      return best;
    }
    default:
      return null;
  }
}
