"use client";

import * as React from "react";

import type { Direction } from "@/lib/reader/detect";
import { isJump, useJumpBack } from "@/lib/reader/jump-back";
import { PageThumbs } from "@/lib/reader/page-thumbs";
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

import { PageBrowser } from "./PageBrowser";
import { PageFan, useFanCardWidth, useGlide } from "./PageFan";
import {
  KIND_DISPLAY_ORDER,
  KIND_DOT_BG,
  useMarkerKindsByPage,
  type DotKind,
} from "./PageThumbParts";

/** Pages shown on each side of the one under the mouse. */
const FAN_REACH = 2;
/** Thumbnails loaded around the open page once the line is up, after a
 *  moment so the page itself goes first; using the line loads the rest. */
const WARM_REACH = 30;
const WARM_LANES = 3;
const WARM_DELAY_MS = 500;
const SCRUB_LANES = 6;
/** How long the mouse may stray before its pages go. */
const HOVER_GRACE_MS = 250;

/** What the line is pointing at, as distinct from the open page. */
type Preview = { page: number; slow: boolean };
/** Touch browsing: the page in the middle, and the issue it belongs to. */
type Browse = Preview & { issueId: string };

/**
 * Page line: one tick per page along the reader's bottom edge. With a
 * mouse, hovering raises the pages around the pointer and a click or drag
 * goes to one on release. The raised pages are part of the line: the mouse
 * can move up onto them and browse and click from there. With a finger the line only browses: the pages
 * stay up after it lifts (`PageBrowser`), and the open page changes when
 * one is chosen. Raising the finger slows the scrub (`scrubRate`).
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
  onBrowsing,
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
  /** Pages are raised over the open one, by touch or by mouse. */
  onBrowsing: (browsing: boolean) => void;
}) {
  const setPage = useReaderStore((s) => s.setPage);
  const always = useReaderStore((s) => s.pageLine === "always");
  const shown = useReaderStore(pageLineShown);
  const markerKinds = useMarkerKindsByPage(issueId);
  const trackRef = React.useRef<HTMLDivElement>(null);
  const [width, setWidth] = React.useState(0);
  const cardWidth = useFanCardWidth();
  const [preview, setPreview] = React.useState<Preview | null>(null);
  const [browse, setBrowse] = React.useState<Browse | null>(null);
  const [dragging, setDragging] = React.useState(false);
  const drag = React.useRef<{
    id: number;
    touch: boolean;
    /** Scrub position: the pointer's x, or behind it when slowed. */
    pos: number;
    lastX: number;
    page: number;
    /** Height the press began at: a mouse on the raised pages is already
     *  above the line. */
    base: number;
  } | null>(null);

  const strayed = React.useRef<ReturnType<typeof setTimeout>>(undefined);
  React.useEffect(() => () => clearTimeout(strayed.current), []);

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

  const open = mounted && shown;
  const rtl = direction === "rtl";
  const first = Math.min(...visiblePages);
  const last = Math.max(...visiblePages);

  const urlFor = React.useCallback(
    (page: number) =>
      withContentVersion(
        `${pageThumbUrl(issueId, page)}?variant=strip`,
        urlVersion,
      ),
    [issueId, urlVersion],
  );
  const thumbs = React.useMemo(
    () => new PageThumbs(urlFor, totalPages),
    [urlFor, totalPages],
  );
  // The open page may still move under it: a webtoon scroll runs on after
  // the finger has gone to the line.
  const browsing = browse !== null && browse.issueId === issueId && open;
  // Gone with the line or the issue, not back when they are.
  if (browse !== null && !browsing) setBrowse(null);
  if (preview !== null && !shown) setPreview(null);
  const raised = browsing || preview !== null;
  const target = browsing ? Math.round(browse.page) : (preview?.page ?? null);
  React.useEffect(() => {
    if (target !== null) {
      thumbs.aim(target, totalPages, SCRUB_LANES);
      return;
    }
    if (!open) return;
    const timer = setTimeout(
      () => thumbs.aim(first, WARM_REACH, WARM_LANES),
      WARM_DELAY_MS,
    );
    return () => clearTimeout(timer);
  }, [thumbs, target, open, first, totalPages]);
  React.useEffect(() => () => thumbs.pause(), [thumbs]);

  React.useEffect(() => {
    onBrowsing(raised);
    return () => onBrowsing(false);
  }, [raised, onBrowsing]);
  const closeBrowser = React.useCallback(() => setBrowse(null), []);

  if (totalPages <= 1) return null;

  const goTo = (page: number) => {
    if (isJump(visiblePages, page)) {
      useJumpBack.getState().noteJump(first, page);
    }
    setPage(page);
  };

  const pointAt = (x: number, touch: boolean, slow: boolean) => {
    const rect = trackRef.current?.getBoundingClientRect();
    if (!rect) return null;
    const page = scrubPageAt(x, rect, totalPages, direction);
    if (touch) setBrowse({ page, slow, issueId });
    else setPreview({ page, slow });
    return page;
  };

  const endDrag = () => {
    drag.current = null;
    setDragging(false);
    onHold(false);
  };

  return (
    <>
      {browsing ? (
        <PageBrowser
          page={browse.page}
          scrubbing={dragging}
          slow={browse.slow}
          totalPages={totalPages}
          visiblePages={visiblePages}
          direction={direction}
          thumbs={thumbs}
          urlFor={urlFor}
          onBrowse={(page) => setBrowse({ page, slow: false, issueId })}
          onPick={(page) => {
            setBrowse(null);
            if (!visiblePages.includes(page)) goTo(page);
          }}
          onClose={closeBrowser}
        />
      ) : null}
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
            const touch = e.pointerType !== "mouse";
            const page = pointAt(e.clientX, touch, false);
            drag.current = {
              id: e.pointerId,
              touch,
              pos: e.clientX,
              lastX: e.clientX,
              page: page ?? first,
              base: Math.min(
                e.clientY,
                e.currentTarget.getBoundingClientRect().top,
              ),
            };
            clearTimeout(strayed.current);
            if (touch) setPreview(null);
            setDragging(true);
            onHold(true);
          }}
          onPointerMove={(e) => {
            const d = drag.current;
            if (!d) {
              if (e.pointerType !== "mouse") return;
              clearTimeout(strayed.current);
              // Going up to click the page in the middle must not change it.
              const climbing = Math.abs(e.movementY) > Math.abs(e.movementX);
              if (!preview || !climbing) pointAt(e.clientX, false, false);
              return;
            }
            if (e.pointerId !== d.id) return;
            const rate = scrubRate(d.base - e.clientY);
            d.pos = scrubAdvance(d.pos, d.lastX, e.clientX, rate);
            d.lastX = e.clientX;
            d.page = pointAt(d.pos, d.touch, rate < 1) ?? d.page;
          }}
          onPointerUp={(e) => {
            const d = drag.current;
            if (!d || e.pointerId !== d.id) return;
            endDrag();
            // A finger only browses: the pages stay up for it to choose from.
            if (d.touch) return;
            // A mouse still over the line keeps its preview until it leaves.
            const rect = e.currentTarget.getBoundingClientRect();
            if (e.clientY < rect.top) setPreview(null);
            goTo(d.page);
          }}
          onPointerCancel={(e) => {
            if (e.pointerId !== drag.current?.id) return;
            endDrag();
            setPreview(null);
            setBrowse(null);
          }}
          onPointerLeave={(e) => {
            if (drag.current || e.pointerType !== "mouse") return;
            clearTimeout(strayed.current);
            strayed.current = setTimeout(
              () => setPreview(null),
              HOVER_GRACE_MS,
            );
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
          {preview ? (
            // As tall as the raised pages; its events are the line's.
            <div
              aria-hidden="true"
              data-testid="page-line-reach"
              className="absolute inset-x-0 bottom-full"
              // The cards, and the page number under them.
              style={{ height: cardWidth * 1.5 + 48 }}
            />
          ) : null}
          <div ref={trackRef} className="relative h-full">
            <PageMarks
              totalPages={totalPages}
              first={first}
              last={last}
              target={target}
              rtl={rtl}
              ticks={scrubShowsTicks(totalPages, width)}
              markerKinds={markerKinds}
            />
            {preview ? (
              <HoverFan
                page={preview.page}
                slow={preview.slow}
                width={width}
                cardWidth={cardWidth}
                totalPages={totalPages}
                visiblePages={visiblePages}
                direction={direction}
                thumbs={thumbs}
                urlFor={urlFor}
              />
            ) : null}
          </div>
        </div>
      </div>
    </>
  );
}

/** The pages around the mouse. The fan and its cards glide together, so
 *  the next page grows into the middle as this one gives it up. */
function HoverFan({
  page,
  slow,
  width,
  cardWidth,
  totalPages,
  direction,
  ...fan
}: {
  page: number;
  slow: boolean;
  width: number;
  cardWidth: number;
  totalPages: number;
  visiblePages: readonly number[];
  direction: Direction;
  thumbs: PageThumbs;
  urlFor: (page: number) => string;
}) {
  const at = useGlide(page);
  const x = scrubPageX(at, totalPages, width, direction);
  return (
    <div
      aria-hidden="true"
      data-testid="page-line-preview"
      className="pointer-events-none absolute bottom-full mb-2"
      style={{
        left: scrubPreviewLeft(x, cardWidth, width, 0) + cardWidth / 2,
      }}
    >
      <div className="absolute bottom-7">
        <PageFan
          at={at}
          totalPages={totalPages}
          direction={direction}
          reach={FAN_REACH}
          cardWidth={cardWidth}
          {...fan}
        />
      </div>
      <span className="absolute bottom-0 -translate-x-1/2 rounded bg-neutral-950/90 px-1.5 py-0.5 text-xs whitespace-nowrap text-neutral-100 tabular-nums">
        {page + 1} / {totalPages}
        {slow ? " · slow" : null}
      </span>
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
