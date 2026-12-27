// @vitest-environment jsdom
/** The "All pages" key opens the page wall and closes it again; every other
 *  reader key stays off while the wall is up. */
import { afterEach, describe, expect, it, vi } from "vitest";
import { act, fireEvent, renderHook } from "@testing-library/react";

import { KEYBIND_DEFAULTS } from "@/lib/reader/keybinds";
import { usePageWall } from "@/lib/reader/page-wall";
import { useReaderKeymap } from "@/lib/reader/use-keymap";

type Opts = Parameters<typeof useReaderKeymap>[0];

function setup() {
  const spies: Record<string, ReturnType<typeof vi.fn>> = {};
  const opts = new Proxy(
    {
      bindings: KEYBIND_DEFAULTS,
      direction: "ltr",
      viewMode: "single",
      markerActive: false,
      showEndCard: false,
      chromeVisible: false,
    },
    {
      get: (target, key: string) =>
        key in target
          ? target[key as keyof typeof target]
          : (spies[key] ??= vi.fn()),
    },
  ) as unknown as Opts;
  renderHook(() => useReaderKeymap(opts));
  return spies;
}

afterEach(() => act(() => usePageWall.getState().setOpen(false)));

describe("all-pages key", () => {
  it("toggles the wall and blocks the other keys while it is open", () => {
    const spies = setup();
    fireEvent.keyDown(window, { key: "m" });
    expect(usePageWall.getState().open).toBe(true);
    fireEvent.keyDown(window, { key: "t" });
    expect(spies.toggleChrome).not.toHaveBeenCalled();
    fireEvent.keyDown(window, { key: "m" });
    expect(usePageWall.getState().open).toBe(false);
    fireEvent.keyDown(window, { key: "t" });
    expect(spies.toggleChrome).toHaveBeenCalledTimes(1);
  });
});
