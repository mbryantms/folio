"use client";

/**
 * Lazy surfaces opened only from the reader's top bar. `ReaderChrome` is a
 * lazy chunk itself, so declaring them here instead of in `lazy.tsx` keeps
 * even their loaders out of the reader's budgeted first-load JS. Same
 * pattern as `lazy.tsx`; anything `Reader` mounts belongs there.
 */
import dynamic from "next/dynamic";

export const preloadReaderSettings = () => import("./ReaderSettings");
/** Settings popover body. Only mounted while the popover is open; the
 *  chrome preloads it on hover / focus / pointerdown of the gear. */
export const ReaderSettings = dynamic(
  () => import("./ReaderSettings").then((m) => m.ReaderSettings),
  {
    ssr: false,
    loading: () => (
      <div
        className="h-72 animate-pulse rounded-md bg-neutral-900/60"
        aria-busy="true"
        aria-label="Loading reader settings"
      />
    ),
  },
);

export const preloadPageWall = () => import("./PageWall");
/** Page wall: every page of the issue as a full-screen grid. Mounted on
 *  first open and kept mounted so its close animation plays. */
export const PageWall = dynamic(
  () => import("./PageWall").then((m) => m.PageWall),
  { ssr: false },
);
