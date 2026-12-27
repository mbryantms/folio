import { create } from "zustand";

/**
 * "Back to page N": where a jump (page line, page wall) left from, until
 * the reader settles in where it landed. Pages are 0-based. Lives in the
 * lazy top-bar chunk; `BackToPage.tsx` draws it.
 */
interface JumpBackState {
  /** Page to go back to; `null` = nothing to offer. */
  from: number | null;
  landed: number;
  /** Page changes since landing. */
  turns: number;
  /** When the jump happened (ms). */
  at: number;
  noteJump: (from: number, to: number) => void;
  notePage: (page: number, scrolls: boolean) => void;
  clear: () => void;
}

/** The offer goes away after this many page turns. */
export const JUMP_BACK_TURNS = 3;
/** A webtoon jump scrolls past the pages on the way; page changes this
 *  soon after it are not the reader's. */
const SCROLL_SETTLE_MS = 2000;

export const useJumpBack = create<JumpBackState>((set, get) => ({
  from: null,
  landed: 0,
  turns: 0,
  at: 0,
  noteJump: (from, to) => {
    // Several jumps in a row are one search: keep the first page left.
    const origin = get().from ?? from;
    if (origin === to) get().clear();
    else set({ from: origin, landed: to, turns: 0, at: Date.now() });
  },
  notePage: (page, scrolls) => {
    const s = get();
    if (s.from === null) return;
    if (page === s.landed && s.turns === 0) return;
    if (scrolls && Date.now() - s.at < SCROLL_SETTLE_MS) return;
    if (page === s.from || s.turns + 1 >= JUMP_BACK_TURNS) s.clear();
    else set({ turns: s.turns + 1 });
  },
  clear: () => set({ from: null, turns: 0 }),
}));

/** Whether going to `to` is a jump, not a turn to the next or previous
 *  page: more than one page past what is on screen. */
export function isJump(visible: readonly number[], to: number): boolean {
  return to < Math.min(...visible) - 1 || to > Math.max(...visible) + 1;
}
