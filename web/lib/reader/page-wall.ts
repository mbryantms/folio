import { create } from "zustand";

interface PageWallState {
  open: boolean;
  setOpen: (open: boolean) => void;
}

/** Open/closed flag of the reader's page wall (`PageWall.tsx`). Kept out
 *  of the main reader store, like the marker drawer's. This file is in the
 *  reader's first load; the wall's logic is in `page-wall-grid.ts`, which
 *  loads with the wall. */
export const usePageWall = create<PageWallState>((set) => ({
  open: false,
  setOpen: (open) => set({ open }),
}));

/** Marks the control that opens the wall (the grid button, or the phone
 *  "More" trigger that lists it), so closing can hand focus back. */
export const PAGE_WALL_OPENER_ATTR = "data-page-wall-opener";
