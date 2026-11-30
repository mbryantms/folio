/**
 * A snapshot of what the browser reports about the screen, the safe areas
 * and the service worker, for the "Copy display details" button in
 * Settings. Layout bugs on devices nobody else has (the iPhone Duo's
 * poses) come down to which of these numbers went stale, and they can
 * only be read on the device itself. Holds no account data.
 */
export interface DisplayDiagnostics {
  at: string;
  path: string;
  userAgent: string;
  standalone: boolean;
  visibility: string;
  inner: [number, number];
  client: [number, number];
  screen: [number, number];
  screenAvail: [number, number];
  devicePixelRatio: number;
  orientation: string | null;
  scroll: [number, number];
  visualViewport: {
    width: number;
    height: number;
    /** What WebKit itself answers, before `guardVisualViewportHeight`. */
    nativeHeight: number | null;
    offsetTop: number;
    offsetLeft: number;
    scale: number;
  } | null;
  /** `env(safe-area-inset-*)`: top, right, bottom, left. */
  envInsets: [number, number, number, number];
  /** `--safe-*` as layout uses them: top, right, bottom, left. */
  safeVars: [number, number, number, number];
  /** `--safe-top` set on `<html>` by `SafeAreaProbe`, if pinned. */
  pinnedSafeTop: string | null;
  rootVars: Record<string, string>;
  /** Top and height of the first page header and of `#top-edge`. */
  header: [number, number] | null;
  topEdge: [number, number] | null;
  /** Heights of `100svh`, `100lvh` and `100dvh`: a stale one disagrees
   *  with `inner`. */
  viewportUnits: [number, number, number];
  /** The desktop sidebar rail: its box, the track it sticks within, and
   *  how it is positioned. `null` when no rail is shown. */
  rail: {
    box: [number, number];
    track: [number, number] | null;
    position: string;
    top: string;
  } | null;
  /** Anything that can stop sticky bars from sticking: a scroll lock left
   *  on `<body>`, or an ancestor of the rail that clips or scrolls. */
  scrolling: {
    html: string;
    body: string;
    bodyLocked: boolean;
    bodyStyle: string | null;
    clippingAncestors: string[];
  };
  serviceWorker: {
    controller: string | null;
    active: string | null;
    waiting: string | null;
    installing: string | null;
  } | null;
}

function measure(padding: string): [number, number, number, number] {
  const probe = document.createElement("div");
  probe.style.cssText = `position:fixed;visibility:hidden;pointer-events:none;padding:${padding}`;
  document.body.appendChild(probe);
  const style = getComputedStyle(probe);
  const px = (value: string) => Number.parseFloat(value) || 0;
  const result: [number, number, number, number] = [
    px(style.paddingTop),
    px(style.paddingRight),
    px(style.paddingBottom),
    px(style.paddingLeft),
  ];
  probe.remove();
  return result;
}

function box(element: Element | null): [number, number] | null {
  if (!element) return null;
  const rect = element.getBoundingClientRect();
  return [Math.round(rect.top), Math.round(rect.height)];
}

function unitHeights(): [number, number, number] {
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

function overflowOf(element: Element): string {
  const style = getComputedStyle(element);
  return `${style.overflowX}/${style.overflowY}`;
}

function railDetails(): Pick<DisplayDiagnostics, "rail"> & {
  clippingAncestors: string[];
} {
  const rail = [
    ...document.querySelectorAll('[data-slot="sidebar-container"]'),
  ].find((element) => element.getBoundingClientRect().width > 0);
  if (!rail) return { rail: null, clippingAncestors: [] };
  const style = getComputedStyle(rail);
  const clippingAncestors: string[] = [];
  for (let e = rail.parentElement; e; e = e.parentElement) {
    const overflow = overflowOf(e);
    if (overflow !== "visible/visible")
      clippingAncestors.push(`${e.tagName.toLowerCase()} ${overflow}`);
  }
  return {
    rail: {
      box: box(rail)!,
      track: box(rail.parentElement),
      position: style.position,
      top: style.top,
    },
    clippingAncestors,
  };
}

export async function collectDisplayDiagnostics(): Promise<DisplayDiagnostics> {
  const root = document.documentElement;
  const rootStyle = getComputedStyle(root);
  const viewport = window.visualViewport;
  const { rail, clippingAncestors } = railDetails();
  const nativeHeight = viewport
    ? (Object.getOwnPropertyDescriptor(
        Object.getPrototypeOf(viewport) as object,
        "height",
      )?.get?.call(viewport) as number | undefined)
    : undefined;
  let serviceWorker: DisplayDiagnostics["serviceWorker"] = null;
  if ("serviceWorker" in navigator) {
    const registration = await navigator.serviceWorker
      .getRegistration()
      .catch(() => undefined);
    serviceWorker = {
      controller: navigator.serviceWorker.controller?.state ?? null,
      active: registration?.active?.state ?? null,
      waiting: registration?.waiting?.state ?? null,
      installing: registration?.installing?.state ?? null,
    };
  }
  return {
    at: new Date().toISOString(),
    path: window.location.pathname,
    userAgent: navigator.userAgent,
    standalone: window.matchMedia("(display-mode: standalone)").matches,
    visibility: document.visibilityState,
    inner: [window.innerWidth, window.innerHeight],
    client: [root.clientWidth, root.clientHeight],
    screen: [window.screen.width, window.screen.height],
    screenAvail: [window.screen.availWidth, window.screen.availHeight],
    devicePixelRatio: window.devicePixelRatio,
    orientation: window.screen.orientation
      ? `${window.screen.orientation.type} ${window.screen.orientation.angle}`
      : null,
    scroll: [Math.round(window.scrollX), Math.round(window.scrollY)],
    visualViewport: viewport
      ? {
          width: viewport.width,
          height: viewport.height,
          nativeHeight: nativeHeight ?? null,
          offsetTop: viewport.offsetTop,
          offsetLeft: viewport.offsetLeft,
          scale: viewport.scale,
        }
      : null,
    envInsets: measure(
      "env(safe-area-inset-top,0px) env(safe-area-inset-right,0px) env(safe-area-inset-bottom,0px) env(safe-area-inset-left,0px)",
    ),
    safeVars: measure(
      "var(--safe-top,0px) var(--safe-right,0px) var(--safe-bottom,0px) var(--safe-left,0px)",
    ),
    pinnedSafeTop: root.style.getPropertyValue("--safe-top") || null,
    rootVars: Object.fromEntries(
      ["--visual-height", "--keyboard-inset", "--topbar-h"].map((name) => [
        name,
        rootStyle.getPropertyValue(name).trim(),
      ]),
    ),
    header: box(document.querySelector("header")),
    topEdge: box(document.getElementById("top-edge")),
    viewportUnits: unitHeights(),
    rail,
    scrolling: {
      html: overflowOf(root),
      body: overflowOf(document.body),
      bodyLocked: document.body.hasAttribute("data-scroll-locked"),
      bodyStyle: document.body.getAttribute("style"),
      clippingAncestors,
    },
    serviceWorker,
  };
}
