import { isStandaloneDisplay } from "@/lib/pwa/display-mode";

/**
 * Installed app: the viewport WebKit hands back after a return from
 * another app can be shorter than the one the app started with.
 *
 * Measured on the iPhone Duo (unfolded, landscape, 2026-11-30): a fresh
 * launch is right; switch to another app and back, and the page is laid
 * out in 587px while `100lvh` still says 669px. The 82px difference is a
 * blank band above the app, where the status bar would be if it were not
 * in the side column. Every number the page can read is self-consistent
 * (header at 0, no top inset), so nothing in the layout can close the
 * gap; only WebKit recomputing the viewport can.
 *
 * An installed app has no browser toolbars, so there `100svh` shorter
 * than `100lvh` (with no keyboard up) is this state. When it shows after
 * a return to the foreground, the viewport meta is rewritten, which makes
 * WebKit work the viewport out again. Bounded: a few tries per return, so
 * a device where the two units differ for good is not nudged forever.
 *
 * Whether the rewrite cures it on the Duo is NOT verified; the log below
 * (in Settings → Copy display details) records each check and try so the
 * next capture from the device says.
 */
export interface ViewportEvent {
  /** Seconds since the page loaded. */
  t: number;
  why: string;
  inner: [number, number];
  /** `100svh`, `100lvh`, `100dvh`. */
  units: [number, number, number];
  visible: boolean;
}

const LOG_LIMIT = 40;
const MAX_TRIES_PER_RETURN = 3;
const RETRY_MS = 400;
/** Below this the two units agree (rounding, a hairline). */
const SHRUNK_PX = 20;

const log: ViewportEvent[] = [];

/** Checks and tries since the page loaded, oldest first. */
export function viewportLog(): ViewportEvent[] {
  return log.slice();
}

export function unitHeights(): [number, number, number] {
  const probe = document.createElement("div");
  probe.style.cssText =
    "position:fixed;visibility:hidden;pointer-events:none;width:0";
  document.body.appendChild(probe);
  const heights = ["100svh", "100lvh", "100dvh"].map((height) => {
    probe.style.height = height;
    return Math.round(probe.getBoundingClientRect().height);
  }) as [number, number, number];
  probe.remove();
  return heights;
}

function record(why: string): ViewportEvent {
  const event: ViewportEvent = {
    t: Math.round(performance.now() / 100) / 10,
    why,
    inner: [window.innerWidth, window.innerHeight],
    units: unitHeights(),
    visible: document.visibilityState === "visible",
  };
  log.push(event);
  if (log.length > LOG_LIMIT) log.shift();
  return event;
}

/** The small viewport is shorter than the large one although nothing
 *  (toolbar, keyboard, pinch zoom) accounts for it. */
export function viewportShrunk(
  units: [number, number, number],
  standalone: boolean,
): boolean {
  if (!standalone) return false;
  const viewport = window.visualViewport;
  if (viewport && viewport.scale !== 1) return false;
  if (
    document.activeElement?.matches("input, textarea, [contenteditable=true]")
  )
    return false;
  return units[1] - units[0] > SHRUNK_PX;
}

/** Rewrite the viewport meta and put it back: the change is what makes
 *  WebKit recompute; the content ends up as it was. */
function nudge() {
  const metas = document.querySelectorAll<HTMLMetaElement>(
    'meta[name="viewport"]',
  );
  const meta = metas[metas.length - 1];
  if (!meta) return;
  const content = meta.content;
  meta.content = `${content}, `;
  requestAnimationFrame(() => {
    meta.content = content;
  });
}

export function installViewportResume(): () => void {
  let tries = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  const check = (why: string) => {
    const event = record(why);
    if (!event.visible) return;
    if (!viewportShrunk(event.units, isStandaloneDisplay())) return;
    if (tries >= MAX_TRIES_PER_RETURN) return;
    tries++;
    nudge();
    record(`nudge ${tries}`);
    clearTimeout(timer);
    timer = setTimeout(() => check("after nudge"), RETRY_MS);
  };
  const onVisibility = () => {
    if (document.visibilityState === "visible") tries = 0;
    check(`visibility ${document.visibilityState}`);
  };
  const onPageShow = () => {
    tries = 0;
    check("pageshow");
  };
  let resizeTimer: ReturnType<typeof setTimeout> | undefined;
  const onResize = () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => check("resize"), 150);
  };
  check("start");
  document.addEventListener("visibilitychange", onVisibility);
  window.addEventListener("pageshow", onPageShow);
  window.addEventListener("resize", onResize);
  return () => {
    clearTimeout(timer);
    clearTimeout(resizeTimer);
    document.removeEventListener("visibilitychange", onVisibility);
    window.removeEventListener("pageshow", onPageShow);
    window.removeEventListener("resize", onResize);
  };
}
