import type { Direction } from "./detect";

/**
 * Pure geometry + key mapping behind the reader's page line
 * (`EdgeLine.tsx`): the ticks along the bottom edge that jump to a page,
 * with thumbnails rising around the pointer.
 *
 * Pages are 0-based here (the store's `currentPage`); the UI shows them
 * 1-based. In RTL the bar runs right to left — page 1 sits at the right
 * edge, matching the progress fill.
 */

function clamp(n: number, lo: number, hi: number): number {
  return Math.min(hi, Math.max(lo, n));
}

/** Fraction along the bar (in reading order, 0 = first page) of `page`. */
export function scrubFraction(page: number, totalPages: number): number {
  if (totalPages <= 1) return 0;
  return clamp(page / (totalPages - 1), 0, 1);
}

/** The page under a pointer at `clientX` over a bar spanning `rect`. */
export function scrubPageAt(
  clientX: number,
  rect: { left: number; width: number },
  totalPages: number,
  direction: Direction,
): number {
  if (totalPages <= 1 || rect.width <= 0) return 0;
  let frac = clamp((clientX - rect.left) / rect.width, 0, 1);
  if (direction === "rtl") frac = 1 - frac;
  return Math.round(frac * (totalPages - 1));
}

/** Visual x offset (px from the bar's left edge) of `page`'s position. */
export function scrubPageX(
  page: number,
  totalPages: number,
  width: number,
  direction: Direction,
): number {
  const f = scrubFraction(page, totalPages);
  return (direction === "rtl" ? 1 - f : f) * width;
}

/** Left edge (px) of the preview fan's middle card (`cardWidth` wide)
 *  centred on `x`, kept `margin` px inside a line of `width`. */
export function scrubPreviewLeft(
  x: number,
  cardWidth: number,
  width: number,
  margin = 8,
): number {
  const max = Math.max(margin, width - cardWidth - margin);
  return clamp(x - cardWidth / 2, margin, max);
}

/**
 * Target page for a key pressed on the focused line, or `null` when
 * the key isn't the slider's. `visible` is the span on screen (one page,
 * or a double-page spread): forward steps count from its last page and
 * backward steps from its first, so one press always leaves the spread.
 * Arrow keys step one page; in RTL the horizontal arrows follow the
 * bar's visual direction (← moves toward the end), Up / Down never flip.
 * PageUp / PageDown step a tenth of the issue (at least one page); Home /
 * End go to the first / last page.
 */
export function scrubKeyTarget(
  key: string,
  visible: { first: number; last: number },
  totalPages: number,
  direction: Direction,
): number | null {
  if (totalPages <= 0) return null;
  const big = Math.max(1, Math.round(totalPages / 10));
  const rtl = direction === "rtl";
  let delta: number;
  switch (key) {
    case "ArrowRight":
      delta = rtl ? -1 : 1;
      break;
    case "ArrowLeft":
      delta = rtl ? 1 : -1;
      break;
    case "ArrowUp":
      delta = 1;
      break;
    case "ArrowDown":
      delta = -1;
      break;
    case "PageUp":
      delta = big;
      break;
    case "PageDown":
      delta = -big;
      break;
    case "Home":
      return 0;
    case "End":
      return totalPages - 1;
    default:
      return null;
  }
  const from = delta > 0 ? visible.last : visible.first;
  return clamp(from + delta, 0, totalPages - 1);
}

/** Narrowest gap (px) at which one tick per page still reads as ticks. */
export const MIN_TICK_GAP_PX = 4;

/** Whether a line of `width` px has room for one tick per page; a longer
 *  issue gets a continuous bar. */
export function scrubShowsTicks(totalPages: number, width: number): boolean {
  return totalPages > 1 && width / (totalPages - 1) >= MIN_TICK_GAP_PX;
}

/** How fast the scrub follows the finger, by how far above the line it
 *  is: raising it slows the scrub so single pages stay reachable. */
export function scrubRate(rise: number): number {
  if (rise < 60) return 1;
  if (rise < 140) return 0.4;
  return 0.15;
}

/**
 * Next scrub position after the finger moved from `prevX` to `x` at `rate`.
 * A slowed scrub falls behind the finger. Back at full rate it moves up to
 * twice as fast until it has caught up, so it never leaps and both ends of
 * the line stay reachable.
 */
export function scrubAdvance(
  pos: number,
  prevX: number,
  x: number,
  rate: number,
): number {
  const dx = x - prevX;
  if (rate < 1) return pos + dx * rate;
  const reach = Math.abs(dx);
  return pos + dx + clamp(prevX - pos, -reach, reach);
}

/** The fan's own scale: a middle card is this wide (px) at `size` 1. */
export const FAN_CARD_W = 80;
const FAN_CARD_MIN_W = 108;
/** Thumbnails are 400px wide: sharp to here on a 2x screen, and close to
 *  it on a 3x phone, which never gets this wide a card. */
const FAN_CARD_MAX_W = 168;

/**
 * Width (px) of the middle card for a viewport. About a third of the width
 * at most, so both neighbours fit whole on a phone, and about a quarter of
 * the height, so the open page stays in view above the fan.
 */
export function fanCardWidth(viewportW: number, viewportH: number): number {
  const byHeight = (viewportH * 0.24 * 2) / 3;
  return Math.round(
    clamp(Math.min(viewportW * 0.32, byHeight), FAN_CARD_MIN_W, FAN_CARD_MAX_W),
  );
}
/** From the middle card to its neighbour, and between the ones after. */
const FAN_STEP = 78;
const FAN_STEP_FAR = 64;

/**
 * Where the card `offset` pages from the middle sits, as a share of the
 * middle card. `offset` is fractional while the fan glides, so a card
 * grows into the middle as the one before it shrinks away. Cards fade out
 * past `reach`, where they enter and leave.
 */
export function fanCard(
  offset: number,
  reach: number,
): { x: number; scale: number; brightness: number; opacity: number } {
  const dist = Math.abs(offset);
  const near = Math.min(dist, 1);
  const far = Math.max(dist - 1, 0);
  return {
    x: Math.sign(offset) * (near * FAN_STEP + far * FAN_STEP_FAR),
    scale: Math.max(0.6, 1 - near * 0.24 - far * 0.05),
    brightness: Math.max(0.5, 1 - near * 0.3 - far * 0.08),
    opacity: clamp(reach + 1 - dist, 0, 1),
  };
}

/** Pages the fan moves for `dx` px of finger travel across it. Dragging
 *  left brings up the pages on the right. */
export function fanDragPages(
  dx: number,
  size: number,
  direction: Direction,
): number {
  const pages = dx / (FAN_STEP * size);
  return direction === "rtl" ? pages : -pages;
}

/** A glide never starts further away than this, so a long jump runs past
 *  a few pages, not all of them. */
const GLIDE_MAX_PAGES = 8;
const GLIDE_TAU_MS = 70;

/** Position after `dt` ms of gliding from `at` toward `target` (both in
 *  pages, fractional). Lands exactly on `target`. */
export function glideStep(at: number, target: number, dt: number): number {
  const gap = clamp(target - at, -GLIDE_MAX_PAGES, GLIDE_MAX_PAGES);
  const left = gap * Math.exp(-dt / GLIDE_TAU_MS);
  return Math.abs(left) < 0.004 ? target : target - left;
}
