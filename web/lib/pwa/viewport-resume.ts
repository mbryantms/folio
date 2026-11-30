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
 * a return to the foreground, the viewport meta is changed for a moment
 * (see `REMEDIES`) to make WebKit work the viewport out again. Bounded:
 * one try of each remedy per return, so a device where the two units
 * differ for good is not nudged forever.
 *
 * While the app sits in the switcher the Duo lays it out as 466x587; on
 * return the width comes back (867) and the height does not.
 *
 * A second state, same device (2026-11-30, opened folded then unfolded):
 * the heights all agree, but the layout viewport stops following the
 * scroll. Sticky and fixed elements pin to it, so the top bar and the
 * sidebar slide away with the content; at scroll 1775 they sat where
 * scroll 1124 would put them, and `visualViewport.offsetTop` read 651.
 * WebKit's own `visualViewport.height` read 0 at the same time. In an
 * installed app with no keyboard and no pinch zoom the offset is 0 and
 * the height is positive, so either reading is this state, and it gets
 * the same rewrite.
 *
 * Confirmed on the Duo for the short viewport (capture of 2026-11-30):
 * the `fit` remedy took 587px back to 669px within 0.2s. The detached
 * state has not been seen again since, so it is unconfirmed there. The
 * log below (in Settings → Copy display details) records each check and
 * try.
 */
export interface ViewportEvent {
  /** Seconds since the page loaded. */
  t: number;
  why: string;
  inner: [number, number];
  /** `100svh`, `100lvh`, `100dvh`. */
  units: [number, number, number];
  visible: boolean;
  /** `visualViewport.offsetTop` and WebKit's own (unguarded) height. */
  visual: [number, number | null];
}

const LOG_LIMIT = 40;
/** Quiet time before acting on a broken reading. */
const SETTLE_MS = 300;
/** How long a remedy's changed meta stays before the original returns. */
const RESTORE_MS = 120;
/** From a remedy to the check of whether it worked. */
const RETRY_MS = 500;
/** Below this the two units agree (rounding, a hairline). */
const SHRUNK_PX = 20;

/** Below this the visual viewport sits on the layout viewport. */
const DETACHED_PX = 20;
const SCROLL_CHECK_MS = 150;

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

/** What WebKit answers for the height, under `guardVisualViewportHeight`. */
function nativeVisualHeight(viewport: VisualViewport): number | null {
  const proto = Object.getPrototypeOf(viewport) as object | null;
  const get = proto
    ? Object.getOwnPropertyDescriptor(proto, "height")?.get
    : undefined;
  const height = get ? (get.call(viewport) as unknown) : viewport.height;
  return typeof height === "number" ? height : null;
}

function visualState(): [number, number | null] {
  const viewport = window.visualViewport;
  if (!viewport) return [0, null];
  return [Math.round(viewport.offsetTop), nativeVisualHeight(viewport)];
}

function record(why: string): ViewportEvent {
  const event: ViewportEvent = {
    t: Math.round(performance.now() / 100) / 10,
    why,
    inner: [window.innerWidth, window.innerHeight],
    units: unitHeights(),
    visible: document.visibilityState === "visible",
    visual: visualState(),
  };
  log.push(event);
  if (log.length > LOG_LIMIT) log.shift();
  return event;
}

/** Installed app with nothing (keyboard, pinch zoom) that moves or
 *  resizes the visual viewport by design. */
function undisturbed(standalone: boolean): boolean {
  if (!standalone) return false;
  const viewport = window.visualViewport;
  if (viewport && viewport.scale !== 1) return false;
  return !document.activeElement?.matches(
    "input, textarea, [contenteditable=true]",
  );
}

/** The small viewport is shorter than the large one although nothing
 *  (toolbar, keyboard, pinch zoom) accounts for it. */
export function viewportShrunk(
  units: [number, number, number],
  standalone: boolean,
): boolean {
  return undisturbed(standalone) && units[1] - units[0] > SHRUNK_PX;
}

/** The visual viewport has left the layout viewport behind, or WebKit no
 *  longer knows its height, although nothing accounts for it. */
export function viewportDetached(
  visual: [number, number | null],
  standalone: boolean,
): boolean {
  if (!undisturbed(standalone)) return false;
  const [offsetTop, height] = visual;
  return offsetTop > DETACHED_PX || (height !== null && !(height > 0));
}

/**
 * The ways tried, in order, to make WebKit work the viewport out again.
 * Each changes what the viewport meta *means* for a moment and puts it
 * back. The first version only appended ", " to the content, which parses
 * to the same viewport: three tries on the Duo left 587px at 587px
 * (capture of 2026-11-30), so every remedy here is a real change.
 *
 * - `fit`: `viewport-fit=cover` to `auto` and back. WebKit switches the
 *   scroll view's inset handling with it, and a stale top inset is what
 *   the blank band looks like.
 * - `height`: add `height=device-height`.
 * - `width`: a fixed width in place of `device-width`.
 */
export const REMEDIES = ["fit", "height", "width"] as const;
export type Remedy = (typeof REMEDIES)[number];

export function remedyContent(content: string, remedy: Remedy): string {
  switch (remedy) {
    case "fit":
      return /viewport-fit=cover/.test(content)
        ? content.replace("viewport-fit=cover", "viewport-fit=auto")
        : `${content}, viewport-fit=cover`;
    case "height":
      return `${content}, height=device-height`;
    case "width":
      return /width=device-width/.test(content)
        ? content.replace("width=device-width", `width=${window.innerWidth}`)
        : `${content}, width=${window.innerWidth}`;
  }
}

export function installViewportResume(): () => void {
  let tries = 0;
  let timer: ReturnType<typeof setTimeout> | undefined;
  let restore: (() => void) | undefined;
  let restoreTimer: ReturnType<typeof setTimeout> | undefined;
  const nudge = (remedy: Remedy) => {
    const metas = document.querySelectorAll<HTMLMetaElement>(
      'meta[name="viewport"]',
    );
    const meta = metas[metas.length - 1];
    if (!meta) return;
    restore?.();
    const content = meta.content;
    meta.content = remedyContent(content, remedy);
    restore = () => {
      clearTimeout(restoreTimer);
      restore = undefined;
      meta.content = content;
    };
    restoreTimer = setTimeout(() => restore?.(), RESTORE_MS);
  };
  const broken = (event: ViewportEvent) => {
    const standalone = isStandaloneDisplay();
    return (
      viewportShrunk(event.units, standalone) ||
      viewportDetached(event.visual, standalone)
    );
  };
  // A return from the app switcher passes through other sizes (466x587
  // on the Duo) for a moment: act only on what is still wrong once the
  // events stop.
  const attempt = () => {
    const event = record("settled");
    if (!event.visible || !broken(event)) return;
    if (tries >= REMEDIES.length) return;
    const remedy = REMEDIES[tries]!;
    tries++;
    nudge(remedy);
    record(`nudge ${tries} ${remedy}`);
    timer = setTimeout(() => check("after nudge"), RETRY_MS);
  };
  const check = (why: string) => {
    const event = record(why);
    if (!event.visible || !broken(event)) return;
    if (tries >= REMEDIES.length) return;
    clearTimeout(timer);
    timer = setTimeout(attempt, SETTLE_MS);
  };
  const onVisibility = () => {
    if (document.visibilityState !== "visible") {
      check("visibility hidden");
      return;
    }
    tries = 0;
    // The height is already wrong while the app sits in the switcher, so
    // apply the confirmed remedy the moment the app shows instead of
    // after the settle wait (a visible half-second dip on the Duo). It
    // does not count as a try: if the return's later resizes undo it,
    // the settled pass below starts from the first remedy as before.
    const event = record("visibility visible");
    if (!broken(event)) return;
    nudge(REMEDIES[0]);
    record(`early ${REMEDIES[0]}`);
    clearTimeout(timer);
    timer = setTimeout(attempt, SETTLE_MS);
  };
  const onPageShow = () => {
    tries = 0;
    check("pageshow");
  };
  let resizeTimer: ReturnType<typeof setTimeout> | undefined;
  let width = window.innerWidth;
  const onResize = () => {
    clearTimeout(resizeTimer);
    resizeTimer = setTimeout(() => {
      // Folding or unfolding is a new situation: allow tries again.
      if (window.innerWidth !== width) tries = 0;
      width = window.innerWidth;
      check("resize");
    }, 150);
  };
  // The detached state only shows once the page is scrolled, long after
  // the unfold that caused it. Healthy scrolls are not logged.
  let scrollTimer: ReturnType<typeof setTimeout> | undefined;
  const onVisualScroll = () => {
    clearTimeout(scrollTimer);
    scrollTimer = setTimeout(() => {
      if (document.visibilityState !== "visible") return;
      if (viewportDetached(visualState(), isStandaloneDisplay()))
        check("scroll");
    }, SCROLL_CHECK_MS);
  };
  const visual = window.visualViewport;
  check("start");
  visual?.addEventListener("scroll", onVisualScroll);
  document.addEventListener("visibilitychange", onVisibility);
  window.addEventListener("pageshow", onPageShow);
  window.addEventListener("resize", onResize);
  return () => {
    clearTimeout(timer);
    clearTimeout(resizeTimer);
    clearTimeout(scrollTimer);
    restore?.();
    visual?.removeEventListener("scroll", onVisualScroll);
    document.removeEventListener("visibilitychange", onVisibility);
    window.removeEventListener("pageshow", onPageShow);
    window.removeEventListener("resize", onResize);
  };
}
