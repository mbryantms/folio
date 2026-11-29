// @vitest-environment jsdom
import { act, render } from "@testing-library/react";
import { expect, it } from "vitest";
import {
  guardVisualViewportHeight,
  VisualViewportSync,
} from "@/components/VisualViewportSync";
it("clears keyboard space without moving sheets during pinch magnification", () => {
  const viewport = Object.assign(new EventTarget(), {
    height: 500,
    offsetTop: 0,
    scale: 1,
  });
  Object.defineProperty(window, "visualViewport", {
    configurable: true,
    value: viewport,
  });
  Object.defineProperty(window, "innerHeight", {
    configurable: true,
    value: 800,
  });
  const { unmount } = render(<VisualViewportSync />);
  expect(
    document.documentElement.style.getPropertyValue("--keyboard-inset"),
  ).toBe("300px");
  viewport.scale = 2;
  viewport.height = 250;
  act(() => {
    viewport.dispatchEvent(new Event("resize"));
  });
  expect(
    document.documentElement.style.getPropertyValue("--keyboard-inset"),
  ).toBe("300px");
  viewport.scale = 1;
  viewport.height = 800;
  act(() => {
    viewport.dispatchEvent(new Event("resize"));
  });
  expect(
    document.documentElement.style.getPropertyValue("--keyboard-inset"),
  ).toBe("0px");
  unmount();
  Object.defineProperty(window, "visualViewport", {
    configurable: true,
    value: undefined,
  });
});

it("ignores the iPhone Duo's negative visualViewport height", () => {
  // iOS 27 on the iPhone Duo reports -33554432 after an unfold and fold.
  const viewport = Object.assign(new EventTarget(), {
    height: -33554432,
    offsetTop: 0,
    scale: 1,
  });
  Object.defineProperty(window, "visualViewport", {
    configurable: true,
    value: viewport,
  });
  Object.defineProperty(window, "innerHeight", {
    configurable: true,
    value: 800,
  });
  const { unmount } = render(<VisualViewportSync />);
  const style = document.documentElement.style;
  expect(style.getPropertyValue("--visual-height")).toBe("800px");
  expect(style.getPropertyValue("--keyboard-inset")).toBe("0px");
  unmount();
  Object.defineProperty(window, "visualViewport", {
    configurable: true,
    value: undefined,
  });
});

it("shadows the native height getter so every reader gets a usable height", () => {
  let native = -33554432;
  class FakeViewport extends EventTarget {
    offsetTop = 0;
    scale = 2;
    get height() {
      return native;
    }
  }
  const viewport = new FakeViewport();
  Object.defineProperty(window, "innerHeight", {
    configurable: true,
    value: 800,
  });
  const restore = guardVisualViewportHeight(
    viewport as unknown as VisualViewport,
  );
  // Layout viewport height in visual-viewport units (pinch zoom 2x).
  expect(viewport.height).toBe(400);
  native = 612;
  expect(viewport.height).toBe(612);
  native = Number.NaN;
  expect(viewport.height).toBe(400);
  restore();
  native = -1;
  expect(viewport.height).toBe(-1);
});
