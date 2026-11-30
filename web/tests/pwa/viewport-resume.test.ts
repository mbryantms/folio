// @vitest-environment jsdom
import { afterEach, beforeEach, expect, it, vi } from "vitest";
import { installViewportResume, viewportLog } from "@/lib/pwa/viewport-resume";

/** What the device reports: `100svh` / `100lvh` / `100dvh` in px. */
let units = { svh: 669, lvh: 669, dvh: 669 };
let standalone = true;
let meta: HTMLMetaElement;
const CONTENT = "width=device-width, initial-scale=1, viewport-fit=cover";

beforeEach(() => {
  vi.useFakeTimers();
  units = { svh: 669, lvh: 669, dvh: 669 };
  standalone = true;
  meta = document.createElement("meta");
  meta.name = "viewport";
  meta.content = CONTENT;
  document.head.appendChild(meta);
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(
    function (this: Element) {
      const unit = (this as HTMLElement).style.height.replace("100", "");
      const height = units[unit as keyof typeof units] ?? 0;
      return { top: 0, left: 0, width: 0, height } as DOMRect;
    },
  );
  vi.spyOn(window, "matchMedia").mockImplementation(
    (query: string) =>
      ({ matches: standalone && query.includes("standalone") }) as never,
  );
  vi.stubGlobal("requestAnimationFrame", (cb: FrameRequestCallback) => {
    setTimeout(() => cb(0), 16);
    return 0;
  });
});
afterEach(() => {
  meta.remove();
  vi.useRealTimers();
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

function comeBack() {
  document.dispatchEvent(new Event("visibilitychange"));
}

it("leaves a healthy viewport alone", () => {
  const set = vi.spyOn(meta, "content", "set");
  const dispose = installViewportResume();
  comeBack();
  vi.advanceTimersByTime(2000);
  expect(set).not.toHaveBeenCalled();
  dispose();
});

it("rewrites the viewport meta when the app returns shrunk, and restores it", () => {
  const dispose = installViewportResume();
  // The Duo after a switch to another app and back (2026-11-30).
  units = { svh: 587, lvh: 669, dvh: 587 };
  const set = vi.spyOn(meta, "content", "set");
  comeBack();
  expect(set).toHaveBeenCalledTimes(1);
  expect(meta.content).not.toBe(CONTENT);
  // WebKit recomputes: the viewport is whole again.
  units = { svh: 669, lvh: 669, dvh: 669 };
  vi.advanceTimersByTime(2000);
  expect(meta.content).toBe(CONTENT);
  expect(set).toHaveBeenCalledTimes(2);
  expect(viewportLog().map((e) => e.why)).toEqual(
    expect.arrayContaining(["start", "nudge 1", "after nudge"]),
  );
  dispose();
});

it("gives up after a few tries when the viewport stays short", () => {
  const dispose = installViewportResume();
  units = { svh: 587, lvh: 669, dvh: 587 };
  comeBack();
  vi.advanceTimersByTime(10_000);
  const nudges = viewportLog().filter((e) => e.why.startsWith("nudge"));
  expect(nudges.at(-1)!.why).toBe("nudge 3");
  expect(meta.content).toBe(CONTENT);
  // The next return to the app tries again.
  comeBack();
  expect(viewportLog().at(-1)!.why).toBe("nudge 1");
  dispose();
});

it("does nothing in a browser tab, where toolbars shrink the viewport", () => {
  standalone = false;
  units = { svh: 587, lvh: 669, dvh: 587 };
  const set = vi.spyOn(meta, "content", "set");
  const dispose = installViewportResume();
  comeBack();
  vi.advanceTimersByTime(2000);
  expect(set).not.toHaveBeenCalled();
  dispose();
});

/** A stand-in visual viewport: the prototype getter is WebKit's answer. */
function stubVisualViewport(state: { offsetTop: number; height: number }) {
  class FakeViewport extends EventTarget {
    scale = 1;
    get offsetTop() {
      return state.offsetTop;
    }
    get height() {
      return state.height;
    }
  }
  const viewport = new FakeViewport();
  vi.stubGlobal("visualViewport", viewport);
  return viewport;
}

it("rewrites the viewport meta when the bars stop following the scroll", () => {
  // The Duo, opened folded then unfolded (2026-11-30): heights agree, but
  // at scroll 1775 the visual viewport sat 651px below the layout one.
  const state = { offsetTop: 0, height: 669 };
  const viewport = stubVisualViewport(state);
  const dispose = installViewportResume();
  const set = vi.spyOn(meta, "content", "set");
  viewport.dispatchEvent(new Event("scroll"));
  vi.advanceTimersByTime(200);
  expect(set).not.toHaveBeenCalled();
  expect(viewportLog().some((e) => e.why === "scroll")).toBe(false);

  state.offsetTop = 651;
  viewport.dispatchEvent(new Event("scroll"));
  vi.advanceTimersByTime(200);
  expect(set).toHaveBeenCalled();
  const seen = viewportLog().find((e) => e.why === "scroll")!;
  expect(seen.visual).toEqual([651, 669]);
  state.offsetTop = 0;
  vi.advanceTimersByTime(2000);
  expect(meta.content).toBe(CONTENT);
  dispose();
});

it("rewrites the viewport meta when WebKit has lost the visual height", () => {
  const state = { offsetTop: 0, height: 0 };
  stubVisualViewport(state);
  const set = vi.spyOn(meta, "content", "set");
  const dispose = installViewportResume();
  expect(set).toHaveBeenCalledTimes(1);
  expect(viewportLog().at(-1)!.why).toBe("nudge 1");
  dispose();
});

it("leaves the offset alone while a field has the keyboard up", () => {
  const state = { offsetTop: 300, height: 380 };
  const viewport = stubVisualViewport(state);
  const input = document.createElement("input");
  document.body.appendChild(input);
  input.focus();
  const set = vi.spyOn(meta, "content", "set");
  const dispose = installViewportResume();
  viewport.dispatchEvent(new Event("scroll"));
  vi.advanceTimersByTime(2000);
  expect(set).not.toHaveBeenCalled();
  input.remove();
  dispose();
});
