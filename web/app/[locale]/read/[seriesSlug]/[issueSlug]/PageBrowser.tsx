"use client";

import * as React from "react";
import { Undo2 } from "lucide-react";

import type { Direction } from "@/lib/reader/detect";
import type { PageThumbs } from "@/lib/reader/page-thumbs";
import { FAN_CARD_W, fanDragPages } from "@/lib/reader/scrub";
import { SWIPE_IGNORE_ATTR } from "@/lib/reader/use-swipe";
import { cn } from "@/lib/utils";

import { PageFan, useFanCardWidth, useGlide } from "./PageFan";

const REACH = 4;
const DRAG_SLOP_PX = 6;
/** How far ahead a flick carries: the distance it would cover in this
 *  long, up to `FLICK_MAX_PAGES`. */
const FLICK_MS = 160;
const FLICK_MAX_PAGES = 6;

const PILL =
  "folio-tap focus-visible:ring-ring relative inline-flex h-9 items-center gap-2 rounded-full border px-3.5 text-sm font-medium whitespace-nowrap shadow-lg transition-colors focus-visible:ring-2 focus-visible:outline-none [&_svg]:size-4";

/**
 * Touch browsing above the page line. It opens as the finger scrubs and
 * stays when the finger lifts: nothing changes the open page until a page
 * is chosen, so looking around never costs the reader their place. Swipe
 * the pages to move through them one by one. "Stay on page N", a tap on
 * the page behind or Escape closes it.
 */
export function PageBrowser({
  page,
  scrubbing,
  slow,
  totalPages,
  visiblePages,
  direction,
  thumbs,
  urlFor,
  onBrowse,
  onPick,
  onClose,
}: {
  /** The middle page; fractional while the pages are swiped. */
  page: number;
  /** A finger is on the line: the buttons wait until it lifts. */
  scrubbing: boolean;
  slow: boolean;
  totalPages: number;
  visiblePages: readonly number[];
  direction: Direction;
  thumbs: PageThumbs;
  urlFor: (page: number) => string;
  onBrowse: (page: number) => void;
  onPick: (page: number) => void;
  onClose: () => void;
}) {
  const at = useGlide(page);
  const cardWidth = useFanCardWidth();
  const size = cardWidth / FAN_CARD_W;
  const drag = React.useRef<{
    id: number;
    startX: number;
    startPage: number;
    moved: boolean;
    lastX: number;
    lastAt: number;
    /** px per ms */
    speed: number;
  } | null>(null);
  /** The click that ends a swipe is not a choice. */
  const swiped = React.useRef(false);

  React.useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if (e.key !== "Escape") return;
      e.preventDefault();
      e.stopPropagation();
      onClose();
    };
    window.addEventListener("keydown", onKey, true);
    return () => window.removeEventListener("keydown", onKey, true);
  }, [onClose]);

  const inIssue = (p: number) => Math.min(totalPages - 1, Math.max(0, p));
  const middle = inIssue(Math.round(page));
  const first = Math.min(...visiblePages);
  const last = Math.max(...visiblePages);
  const here = visiblePages.includes(middle);
  const openPages =
    last > first ? `pages ${first + 1}–${last + 1}` : `page ${first + 1}`;

  return (
    <div
      role="group"
      aria-label="Browse pages"
      data-testid="page-browser"
      {...{ [SWIPE_IGNORE_ATTR]: "" }}
      className="fixed inset-0 z-20"
    >
      <div
        aria-hidden="true"
        data-testid="page-browser-backdrop"
        className="animate-in fade-in absolute inset-0 touch-none bg-black/50 duration-200 motion-reduce:animate-none"
        onClick={onClose}
      />
      <div className="absolute inset-x-0 bottom-[calc(var(--safe-bottom)+var(--page-line-h))] touch-none bg-gradient-to-t from-black via-black/80 to-transparent pt-10 select-none">
        <div
          className="relative overflow-x-clip"
          // The cards are 2:3; a little air above them is swipeable too.
          style={{ height: cardWidth * 1.5 + 10 }}
          onPointerDown={(e) => {
            if (drag.current) return;
            swiped.current = false;
            drag.current = {
              id: e.pointerId,
              startX: e.clientX,
              startPage: page,
              moved: false,
              lastX: e.clientX,
              lastAt: e.timeStamp,
              speed: 0,
            };
          }}
          onPointerMove={(e) => {
            const d = drag.current;
            if (!d || e.pointerId !== d.id) return;
            const dx = e.clientX - d.startX;
            if (!d.moved) {
              if (Math.abs(dx) < DRAG_SLOP_PX) return;
              d.moved = true;
              swiped.current = true;
              try {
                // The card under the finger may slide out of the fan.
                e.currentTarget.setPointerCapture(e.pointerId);
              } catch {
                // Already released: the swipe ends with the next event.
              }
            }
            const dt = Math.max(1, e.timeStamp - d.lastAt);
            d.speed = 0.6 * ((e.clientX - d.lastX) / dt) + 0.4 * d.speed;
            d.lastX = e.clientX;
            d.lastAt = e.timeStamp;
            onBrowse(inIssue(d.startPage + fanDragPages(dx, size, direction)));
          }}
          onPointerUp={(e) => {
            const d = drag.current;
            if (!d || e.pointerId !== d.id) return;
            drag.current = null;
            if (!d.moved) return;
            const resting = e.timeStamp - d.lastAt > 80;
            const carry = resting
              ? 0
              : fanDragPages(d.speed * FLICK_MS, size, direction);
            onBrowse(
              inIssue(
                Math.round(
                  page +
                    Math.min(
                      FLICK_MAX_PAGES,
                      Math.max(-FLICK_MAX_PAGES, carry),
                    ),
                ),
              ),
            );
          }}
          onPointerCancel={(e) => {
            if (e.pointerId !== drag.current?.id) return;
            drag.current = null;
            onBrowse(middle);
          }}
        >
          <div className="absolute bottom-0 left-1/2">
            <PageFan
              at={at}
              totalPages={totalPages}
              visiblePages={visiblePages}
              direction={direction}
              thumbs={thumbs}
              urlFor={urlFor}
              reach={REACH}
              cardWidth={cardWidth}
              onPick={(p) => {
                if (swiped.current) return;
                onPick(p);
              }}
            />
          </div>
        </div>
        {/* The finger on the line reaches up into this row. */}
        <div className="flex h-16 items-center justify-center gap-2 px-2 pb-2">
          {scrubbing ? (
            <span className="text-sm text-neutral-100 tabular-nums">
              {middle + 1} / {totalPages}
              {slow ? " · slow" : null}
            </span>
          ) : (
            <>
              <button
                type="button"
                onClick={onClose}
                className={cn(
                  PILL,
                  "border-neutral-700 bg-neutral-950/90 text-neutral-100 hover:bg-neutral-800",
                )}
              >
                <Undo2 aria-hidden="true" />
                Stay on {openPages}
              </button>
              {here ? null : (
                <button
                  type="button"
                  onClick={() => onPick(middle)}
                  className={cn(
                    PILL,
                    "border-primary bg-primary text-primary-foreground hover:bg-primary/90 tabular-nums",
                  )}
                >
                  Go to page {middle + 1}
                </button>
              )}
            </>
          )}
        </div>
      </div>
    </div>
  );
}
