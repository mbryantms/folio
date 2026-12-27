import { useEffect, useRef, type RefObject } from "react";

/** A `scrollend` that never comes (the smooth scroll never started, or the
 *  browser lacks the event) must not mute tracking for good: a jump also
 *  ends once the page has not scrolled for this long. */
const IDLE_WITH_SCROLLEND_MS = 1000;
const IDLE_WITHOUT_SCROLLEND_MS = 200;

/** Keys that scroll the document natively, which cancels a smooth scroll. */
const SCROLL_KEYS = new Set([
  " ",
  "ArrowUp",
  "ArrowDown",
  "PageUp",
  "PageDown",
  "Home",
  "End",
]);

/** Sub-pixel slack when comparing scroll offsets. */
const SLACK_PX = 2;

type Jump = {
  page: number;
  /** Scroll offset the jump came to rest at; `null` while still moving. */
  restedAt: number | null;
};

/** Scroll offset that puts `el` at the top of the viewport, clamped to what
 *  the document can reach (the last pages can't scroll all the way up). */
function offsetOf(el: HTMLElement): number {
  const max = document.documentElement.scrollHeight - window.innerHeight;
  const top = el.getBoundingClientRect().top + window.scrollY;
  return Math.max(0, Math.min(top, max));
}

/**
 * Two-way link between the webtoon scroll position and `currentPage`:
 *
 * - scrolling reports the most visible `[data-page-idx]` slot via `setPage`;
 * - a `currentPage` set from elsewhere (page strip, jump box, keyboard,
 *   resume) scrolls that page to the top.
 *
 * A jump owns `currentPage` until it has finished. The smooth scroll sweeps
 * every page in between, and reporting one of those shows the wrong page
 * and can start a second scroll to it, stranding the reader there. How long
 * the scroll takes is up to the browser (about 1.5 s for 30 pages in
 * Chromium), so the end is observed (`scrollend`), never assumed from a
 * timer. Input that scrolls the page hands control straight back.
 */
export function useWebtoonPageTracking({
  containerRef,
  issueId,
  totalPages,
  currentPage,
  setPage,
}: {
  containerRef: RefObject<HTMLElement | null>;
  issueId: string;
  totalPages: number;
  currentPage: number;
  setPage: (page: number) => void;
}): void {
  // The last page this hook reported or scrolled to. A `currentPage` that
  // differs came from outside and is a jump.
  const lastObservedPage = useRef(-1);
  const jump = useRef<Jump | null>(null);
  // Set by the tracking effect, called when a jump starts.
  const watchJump = useRef<() => void>(() => {});

  useEffect(() => {
    if (totalPages === 0) return;
    const container = containerRef.current;
    if (!container) return;
    const items = Array.from(
      container.querySelectorAll<HTMLElement>("[data-page-idx]"),
    );
    if (items.length === 0) return;

    const ratios = new Map<number, number>();
    const reportVisible = () => {
      let bestIdx = -1;
      let bestRatio = 0;
      for (const [idx, r] of ratios) {
        if (r > bestRatio) {
          bestRatio = r;
          bestIdx = idx;
        }
      }
      if (bestIdx < 0) return;
      lastObservedPage.current = bestIdx;
      setPage(bestIdx);
    };

    const observer = new IntersectionObserver(
      (entries) => {
        for (const e of entries) {
          const raw = e.target.getAttribute("data-page-idx");
          if (raw === null) continue;
          ratios.set(Number(raw), e.intersectionRatio);
        }
        const j = jump.current;
        if (j) {
          if (j.restedAt === null) return;
          // The callback for the jump's own last frame arrives after
          // `scrollend`. Until the page moves again the target stands,
          // even where a neighbour is as visible (short last pages).
          if (Math.abs(window.scrollY - j.restedAt) < SLACK_PX) return;
          jump.current = null;
        }
        reportVisible();
      },
      { threshold: [0, 0.25, 0.5, 0.75, 1] },
    );
    for (const el of items) observer.observe(el);

    let idleTimer: number | undefined;
    const idleMs =
      "onscrollend" in window
        ? IDLE_WITH_SCROLLEND_MS
        : IDLE_WITHOUT_SCROLLEND_MS;

    const settle = () => {
      window.clearTimeout(idleTimer);
      const j = jump.current;
      if (!j || j.restedAt !== null) return;
      const el = items[j.page];
      if (el && Math.abs(offsetOf(el) - window.scrollY) < SLACK_PX) {
        j.restedAt = window.scrollY;
        return;
      }
      // Stopped somewhere else: show where the reader really is.
      jump.current = null;
      reportVisible();
    };
    const restartIdle = () => {
      window.clearTimeout(idleTimer);
      idleTimer = window.setTimeout(settle, idleMs);
    };
    watchJump.current = () => {
      const j = jump.current;
      const el = j ? items[j.page] : undefined;
      // Already there (instant scroll, or nothing to scroll): no
      // `scrollend` will follow.
      if (el && Math.abs(offsetOf(el) - window.scrollY) < SLACK_PX) settle();
      else restartIdle();
    };
    const onScroll = () => {
      if (jump.current?.restedAt === null) restartIdle();
    };
    const release = () => {
      if (jump.current?.restedAt !== null) return;
      window.clearTimeout(idleTimer);
      jump.current = null;
    };
    // The gesture may stop the scroll without moving the page further, and
    // then no observer callback would follow.
    const onGesture = () => {
      if (jump.current?.restedAt !== null) return;
      release();
      reportVisible();
    };
    const onKeyDown = (e: KeyboardEvent) => {
      if (SCROLL_KEYS.has(e.key)) release();
    };

    window.addEventListener("scroll", onScroll, { passive: true });
    window.addEventListener("scrollend", settle);
    window.addEventListener("wheel", onGesture, { passive: true });
    window.addEventListener("touchmove", onGesture, { passive: true });
    // Capture: runs before the reader keymap, so a key that also turns the
    // page releases the old jump, not the one it is about to start.
    window.addEventListener("keydown", onKeyDown, { capture: true });
    return () => {
      observer.disconnect();
      window.clearTimeout(idleTimer);
      watchJump.current = () => {};
      window.removeEventListener("scroll", onScroll);
      window.removeEventListener("scrollend", settle);
      window.removeEventListener("wheel", onGesture);
      window.removeEventListener("touchmove", onGesture);
      window.removeEventListener("keydown", onKeyDown, { capture: true });
    };
  }, [containerRef, issueId, totalPages, setPage]);

  useEffect(() => {
    if (currentPage === lastObservedPage.current) return;
    const el = containerRef.current?.querySelector<HTMLElement>(
      `[data-page-idx="${currentPage}"]`,
    );
    if (!el) return;
    const reduced = window.matchMedia?.(
      "(prefers-reduced-motion: reduce)",
    ).matches;
    lastObservedPage.current = currentPage;
    jump.current = { page: currentPage, restedAt: null };
    el.scrollIntoView({
      behavior: reduced ? "auto" : "smooth",
      block: "start",
    });
    watchJump.current();
  }, [containerRef, currentPage]);
}
