"use client";

import * as React from "react";

import type { Direction } from "@/lib/reader/detect";
import type { PageThumbs } from "@/lib/reader/page-thumbs";
import {
  FAN_CARD_W,
  fanCard,
  fanCardWidth,
  glideStep,
} from "@/lib/reader/scrub";
import { cn } from "@/lib/utils";

function onResize(listener: () => void) {
  window.addEventListener("resize", listener);
  return () => window.removeEventListener("resize", listener);
}

/** Width (px) of the fan's middle card on this screen. */
export function useFanCardWidth(): number {
  return React.useSyncExternalStore(
    onResize,
    () => fanCardWidth(window.innerWidth, window.innerHeight),
    () => FAN_CARD_W,
  );
}

/** `target`, followed smoothly: every page on the way passes through. */
export function useGlide(target: number): number {
  const [at, setAt] = React.useState(target);
  const current = React.useRef(target);
  React.useEffect(() => {
    if (current.current === target) return;
    const still = window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    let last: number | null = null;
    let raf = requestAnimationFrame(function frame(now) {
      const dt = last === null ? 16 : now - last;
      last = now;
      current.current = still ? target : glideStep(current.current, target, dt);
      setAt(current.current);
      if (current.current !== target) raf = requestAnimationFrame(frame);
    });
    return () => cancelAnimationFrame(raf);
  }, [target]);
  return at;
}

/**
 * The page line's thumbnails, around the point they are placed at: the
 * page at `at` is largest, its neighbours smaller. `at` is fractional while
 * it glides, and every card moves with it. The open page keeps the accent
 * ring wherever it goes.
 */
export function PageFan({
  at,
  totalPages,
  visiblePages,
  direction,
  thumbs,
  urlFor,
  reach,
  cardWidth,
  onPick,
}: {
  at: number;
  totalPages: number;
  visiblePages: readonly number[];
  direction: Direction;
  thumbs: PageThumbs;
  urlFor: (page: number) => string;
  /** Cards on each side of the middle one. */
  reach: number;
  /** Of the middle card, in px (`useFanCardWidth`). */
  cardWidth: number;
  /** Makes the cards buttons. */
  onPick?: (page: number) => void;
}) {
  const loaded = React.useSyncExternalStore(
    thumbs.subscribe,
    thumbs.loaded,
    thumbs.loaded,
  );
  const size = cardWidth / FAN_CARD_W;
  const middle = Math.round(at);
  const cards: React.ReactNode[] = [];
  const from = Math.max(0, Math.ceil(at - reach - 1));
  const to = Math.min(totalPages - 1, Math.floor(at + reach + 1));
  for (let page = from; page <= to; page += 1) {
    const offset = direction === "rtl" ? at - page : page - at;
    const { x, scale, brightness, opacity } = fanCard(offset, reach);
    if (opacity === 0) continue;
    const here = visiblePages.includes(page);
    const Card = onPick ? "button" : "span";
    cards.push(
      <Card
        key={page}
        data-page={page}
        data-middle={page === middle ? "" : undefined}
        {...(onPick
          ? {
              type: "button" as const,
              "aria-label": here
                ? `Page ${page + 1}, open now`
                : `Page ${page + 1}`,
              onClick: () => onPick(page),
            }
          : null)}
        className={cn(
          "absolute bottom-0 left-0 block aspect-[2/3] origin-bottom overflow-hidden rounded-md bg-neutral-900 shadow-xl ring-1 ring-neutral-700",
          "focus-visible:ring-2 focus-visible:ring-neutral-100 focus-visible:outline-none",
          here && "ring-accent ring-2",
        )}
        style={{
          width: cardWidth,
          transform: `translateX(calc(${x * size}px - 50%)) scale(${scale})`,
          filter: `brightness(${brightness})`,
          opacity,
          zIndex: 100 - Math.round(Math.abs(offset) * 10),
        }}
      >
        {loaded.has(page) ? (
          // eslint-disable-next-line @next/next/no-img-element
          <img
            src={urlFor(page)}
            alt=""
            decoding="sync"
            draggable={false}
            className="size-full object-cover"
          />
        ) : (
          // Never an empty tile: the number says which page it will be.
          <span
            aria-hidden="true"
            className="flex size-full items-center justify-center text-sm text-neutral-400 tabular-nums"
          >
            {page + 1}
          </span>
        )}
      </Card>,
    );
  }
  return <>{cards}</>;
}
