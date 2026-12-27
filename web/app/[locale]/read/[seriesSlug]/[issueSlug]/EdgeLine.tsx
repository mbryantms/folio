"use client";

import * as React from "react";

import type { Direction } from "@/lib/reader/detect";
import { isJump, useJumpBack } from "@/lib/reader/jump-back";
import {
  scrubAdvance,
  scrubFraction,
  scrubKeyTarget,
  scrubPageAt,
  scrubPageX,
  scrubPreviewLeft,
  scrubRate,
  scrubShowsTicks,
} from "@/lib/reader/scrub";
import { pageLineShown, useReaderStore } from "@/lib/reader/store";
import { SWIPE_IGNORE_ATTR } from "@/lib/reader/use-swipe";
import { cn } from "@/lib/utils";
import { pageThumbUrl, withContentVersion } from "@/lib/urls";

import {
  KIND_DISPLAY_ORDER,
  KIND_DOT_BG,
  useMarkerKindsByPage,
  type DotKind,
} from "./PageThumbParts";

/** The fan's middle card, and the step from one card to the next (px). */
const CARD_W = 80;
const CARD_STEP = 80;
/** Pages shown on each side of the one under the pointer. */
const FAN = [-2, -1, 0, 1, 2] as const;
/** A touch that neither travels this far nor rests this long is a stray
 *  tap near the bottom edge, not a jump. */
const TOUCH_SLOP_PX = 6;
const TOUCH_HOLD_MS = 250;
/** The pointer has to rest this long before the pages around it load, so
 *  a fast drag does not ask for every page it passes. */
const FAN_SETTLE_MS = 120;

type Preview = { page: number; left: number; touch: boolean; fine: boolean };

/**
 * Page line: one tick per page along the reader's bottom edge. Drag it (or
 * click) to go to a page; while dragging, and while a mouse hovers, the
 * pages around the pointer rise above it. The page changes on release, so
 * crossing a long issue does not fetch every page. Raising the finger
 * slows the scrub (`scrubRate`).
 *
 * When there is no room for a tick per page (`scrubShowsTicks`) it is a
 * continuous bar. RTL runs right to left. A keyboard `role="slider"`:
 * arrows, PageUp / PageDown, Home / End act at once.
 *
 * The line and its touch area sit above `--safe-bottom`: a sideways swipe
 * on the iPhone home indicator switches apps.
 */
export function EdgeLine({
  issueId,
  totalPages,
  visiblePages,
  direction,
  urlVersion,
  onHold,
}: {
  issueId: string;
  totalPages: number;
  /** Pages on screen: one, or both halves of an open spread. */
  visiblePages: readonly number[];
  direction: Direction;
  /** Archive-content `?v=` stamp for thumb URLs (see Reader). */
  urlVersion: string | null;
  /** The line is being dragged or has keyboard focus: the caller keeps
   *  the controls up meanwhile. */
  onHold: (held: boolean) => void;
}) {
  const setPage = useReaderStore((s) => s.setPage);
  const always = useReaderStore((s) => s.pageLine === "always");
  const shown = useReaderStore(pageLineShown);
  const markerKinds = useMarkerKindsByPage(issueId);
  const trackRef = React.useRef<HTMLDivElement>(null);
  const [width, setWidth] = React.useState(0);
  const [preview, setPreview] = React.useState<Preview | null>(null);
  const [dragging, setDragging] = React.useState(false);
  const [loaded, setLoaded] = React.useState<ReadonlySet<number>>(
    () => new Set(),
  );
  const drag = React.useRef<{
    id: number;
    startX: number;
    startedAt: number;
    touch: boolean;
    moved: boolean;
    /** Scrub position: the pointer's x, or behind it when slowed. */
    pos: number;
    lastX: number;
    page: number;
  } | null>(null);

  // Slide in after the first frame, like the top bar.
  const [mounted, setMounted] = React.useState(false);
  React.useEffect(() => {
    const raf = requestAnimationFrame(() => setMounted(true));
    return () => cancelAnimationFrame(raf);
  }, []);

  React.useLayoutEffect(() => {
    const track = trackRef.current;
    if (!track) return;
    const measure = () => setWidth(track.getBoundingClientRect().width);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(track);
    return () => observer.disconnect();
  }, []);

  const previewPage = preview?.page;
  React.useEffect(() => {
    if (previewPage === undefined) return;
    const timer = setTimeout(
      () =>
        setLoaded((prev) => {
          const next = new Set(prev);
          for (const step of FAN) next.add(previewPage + step);
          return next;
        }),
      FAN_SETTLE_MS,
    );
    return () => clearTimeout(timer);
  }, [previewPage]);

  if (totalPages <= 1) return null;

  const open = mounted && shown;
  const rtl = direction === "rtl";
  const first = Math.min(...visiblePages);
  const last = Math.max(...visiblePages);

  const goTo = (page: number) => {
    if (isJump(visiblePages, page)) {
      useJumpBack.getState().noteJump(first, page);
    }
    setPage(page);
  };

  const previewAt = (x: number, touch: boolean, fine: boolean) => {
    const rect = trackRef.current?.getBoundingClientRect();
    if (!rect) return null;
    const page = scrubPageAt(x, rect, totalPages, direction);
    const at = scrubPageX(page, totalPages, rect.width, direction);
    setPreview({
      page,
      left: scrubPreviewLeft(at, CARD_W, rect.width, 0),
      touch,
      fine,
    });
    return page;
  };

  const endDrag = () => {
    drag.current = null;
    setDragging(false);
    onHold(false);
  };

  return (
    <div
      data-slot="page-line"
      data-testid="page-line"
      data-state={open ? "open" : "closed"}
      aria-hidden={open ? undefined : true}
      inert={open ? undefined : true}
      className="pointer-events-none fixed inset-x-0 bottom-0 z-30 h-[calc(var(--page-line-h)+var(--safe-bottom))] transition-transform duration-300 ease-out data-[state=closed]:translate-y-full motion-reduce:transition-none"
    >
      <div
        aria-hidden="true"
        className={cn(
          "absolute inset-0",
          // Solid when it owns a lane; otherwise it matches the top bar.
          always
            ? "bg-black"
            : "standalone:bg-neutral-950 standalone:backdrop-blur-none border-t border-neutral-800/80 bg-neutral-950/85 backdrop-blur",
        )}
      />
      <div
        role="slider"
        tabIndex={0}
        aria-label="Page"
        aria-orientation="horizontal"
        aria-valuemin={1}
        aria-valuemax={totalPages}
        aria-valuenow={first + 1}
        aria-valuetext={
          last > first
            ? `Pages ${first + 1}–${last + 1} of ${totalPages}`
            : `Page ${first + 1} of ${totalPages}`
        }
        data-dragging={dragging ? "" : undefined}
        {...{ [SWIPE_IGNORE_ATTR]: "" }}
        // 24px is the minimum target (WCAG 2.5.8); touch gets more, all of
        // it above the lane, clear of the home indicator.
        className="pointer-events-auto absolute inset-x-0 bottom-(--safe-bottom) h-6 cursor-pointer touch-none pr-[max(0.75rem,var(--safe-right))] pl-[max(0.75rem,var(--safe-left))] select-none focus-visible:ring-2 focus-visible:ring-neutral-100 focus-visible:outline-none focus-visible:ring-inset pointer-coarse:h-9"
        // A press must not take focus: that would hold the controls open.
        onMouseDown={(e) => e.preventDefault()}
        onPointerDown={(e) => {
          if (e.pointerType === "mouse" && e.button !== 0) return;
          if (drag.current) return;
          try {
            e.currentTarget.setPointerCapture(e.pointerId);
          } catch {
            // Synthetic / already-released pointer: the drag still works
            // while the pointer stays over the line.
          }
          const touch = e.pointerType === "touch";
          const page = previewAt(e.clientX, touch, false);
          drag.current = {
            id: e.pointerId,
            startX: e.clientX,
            startedAt: Date.now(),
            touch,
            moved: false,
            pos: e.clientX,
            lastX: e.clientX,
            page: page ?? first,
          };
          setDragging(true);
          onHold(true);
        }}
        onPointerMove={(e) => {
          const d = drag.current;
          if (!d) {
            if (e.pointerType === "mouse") previewAt(e.clientX, false, false);
            return;
          }
          if (e.pointerId !== d.id) return;
          if (Math.abs(e.clientX - d.startX) >= TOUCH_SLOP_PX) d.moved = true;
          const rect = e.currentTarget.getBoundingClientRect();
          const rate = scrubRate(rect.top - e.clientY);
          d.pos = scrubAdvance(d.pos, d.lastX, e.clientX, rate);
          d.lastX = e.clientX;
          d.page = previewAt(d.pos, d.touch, rate < 1) ?? d.page;
        }}
        onPointerUp={(e) => {
          const d = drag.current;
          if (!d || e.pointerId !== d.id) return;
          endDrag();
          // A mouse still over the line keeps its preview until it leaves.
          const rect = e.currentTarget.getBoundingClientRect();
          if (d.touch || e.clientY < rect.top) setPreview(null);
          const meant =
            !d.touch || d.moved || Date.now() - d.startedAt >= TOUCH_HOLD_MS;
          if (meant) goTo(d.page);
        }}
        onPointerCancel={(e) => {
          if (e.pointerId !== drag.current?.id) return;
          endDrag();
          setPreview(null);
        }}
        onPointerLeave={(e) => {
          if (!drag.current && e.pointerType === "mouse") setPreview(null);
        }}
        onFocus={() => onHold(true)}
        onBlur={() => onHold(false)}
        onKeyDown={(e) => {
          if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
          const target = scrubKeyTarget(
            e.key,
            { first, last },
            totalPages,
            direction,
          );
          if (target === null) return;
          e.preventDefault();
          // The reader keymap would otherwise also see PageUp / PageDown.
          e.stopPropagation();
          goTo(target);
        }}
      >
        <div ref={trackRef} className="relative h-full">
          <PageMarks
            totalPages={totalPages}
            first={first}
            last={last}
            target={preview?.page ?? null}
            rtl={rtl}
            ticks={scrubShowsTicks(totalPages, width)}
            markerKinds={markerKinds}
          />
          {preview ? (
            <div
              aria-hidden="true"
              data-testid="page-line-preview"
              className={cn(
                "pointer-events-none absolute bottom-full",
                // Clear of the finger.
                preview.touch ? "mb-8" : "mb-2",
              )}
              style={{ left: preview.left, width: CARD_W }}
            >
              {FAN.map((step) => {
                const page = preview.page + (rtl ? -step : step);
                if (page < 0 || page >= totalPages) return null;
                const middle = step === 0;
                return (
                  <span
                    key={page}
                    className={cn(
                      "absolute bottom-7 h-30 w-20 origin-bottom overflow-hidden rounded-md bg-neutral-900 shadow-xl ring-1 ring-neutral-700",
                      middle && "ring-accent z-10 ring-2",
                    )}
                    style={{
                      left: step * CARD_STEP,
                      transform: `scale(${1 - Math.abs(step) * 0.14})`,
                      filter: `brightness(${1 - Math.abs(step) * 0.2})`,
                    }}
                  >
                    {middle || loaded.has(page) ? (
                      // eslint-disable-next-line @next/next/no-img-element
                      <img
                        src={withContentVersion(
                          `${pageThumbUrl(issueId, page)}?variant=strip`,
                          urlVersion,
                        )}
                        alt=""
                        decoding="async"
                        draggable={false}
                        className="size-full object-cover"
                      />
                    ) : null}
                  </span>
                );
              })}
              <span className="absolute bottom-0 left-1/2 -translate-x-1/2 rounded bg-neutral-950/90 px-1.5 py-0.5 text-xs whitespace-nowrap text-neutral-100 tabular-nums">
                {preview.page + 1} / {totalPages}
                {preview.fine ? " · slow" : null}
              </span>
            </div>
          ) : null}
        </div>
      </div>
    </div>
  );
}

/** The marks themselves, bottom-aligned in the lane: a tick per page, or a
 *  bar; a dot over each marked page either way. */
const PageMarks = React.memo(function PageMarks({
  totalPages,
  first,
  last,
  target,
  rtl,
  ticks,
  markerKinds,
}: {
  totalPages: number;
  first: number;
  last: number;
  /** Page under the pointer. */
  target: number | null;
  rtl: boolean;
  ticks: boolean;
  markerKinds: ReadonlyMap<number, ReadonlySet<DotKind>>;
}) {
  const at = (page: number) => {
    const f = scrubFraction(page, totalPages);
    return `${(rtl ? 1 - f : f) * 100}%`;
  };
  return (
    <div
      aria-hidden="true"
      data-marks={ticks ? "ticks" : "bar"}
      className="absolute inset-x-0 bottom-0 h-(--page-line-h)"
    >
      {ticks ? (
        Array.from({ length: totalPages }, (_, page) => {
          const here = page >= first && page <= last;
          return (
            <span
              key={page}
              data-here={here ? "" : undefined}
              className={cn(
                "absolute bottom-1 -translate-x-1/2 rounded-full",
                here
                  ? "bg-accent h-3 w-1"
                  : page === target
                    ? "h-3 w-0.5 bg-neutral-100"
                    : page < first
                      ? "h-1.5 w-0.5 bg-neutral-300"
                      : "h-1.5 w-0.5 bg-neutral-500",
              )}
              style={{ left: at(page) }}
            />
          );
        })
      ) : (
        <>
          <span className="absolute inset-x-0 bottom-1.5 h-1 rounded-full bg-neutral-500" />
          <span
            className={cn(
              "absolute bottom-1.5 h-1 rounded-full bg-neutral-300",
              rtl ? "right-0" : "left-0",
            )}
            style={{ width: `${scrubFraction(first, totalPages) * 100}%` }}
          />
          <span
            data-here=""
            className="bg-accent absolute bottom-0.5 h-3 w-1.5 -translate-x-1/2 rounded-full"
            style={{ left: at(first) }}
          />
          {target !== null ? (
            <span
              className="absolute bottom-0.5 h-3 w-0.5 -translate-x-1/2 rounded-full bg-neutral-100"
              style={{ left: at(target) }}
            />
          ) : null}
        </>
      )}
      {[...markerKinds].map(([page, kinds]) => {
        const kind = KIND_DISPLAY_ORDER.find((k) => kinds.has(k));
        return kind && page < totalPages ? (
          <span
            key={`marker-${page}`}
            data-marker-page={page}
            className={cn(
              "absolute top-0.5 size-1 -translate-x-1/2 rounded-full",
              KIND_DOT_BG[kind],
            )}
            style={{ left: at(page) }}
          />
        ) : null;
      })}
    </div>
  );
});
