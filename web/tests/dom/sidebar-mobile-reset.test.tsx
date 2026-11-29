// @vitest-environment jsdom
/**
 * A foldable crosses the phone / desktop line while the app runs (iPhone
 * Duo: 669px upright, 951px on its side). The vendored provider keeps
 * `openMobile` while the phone sheet is unmounted, so a nav sheet left open
 * before unfolding reopened by itself, with the page locked behind it, once
 * the phone was folded again. The Folio provider closes it on the way out.
 */
import { act, render, screen } from "@testing-library/react";
import { afterEach, expect, it, vi } from "vitest";

vi.mock("@/lib/api/queries", () => ({ useMe: () => ({ data: undefined }) }));

import { AppSidebarProvider, useSidebar } from "@/components/folio/sidebar";

const listeners = new Set<() => void>();
const realMatchMedia = window.matchMedia;

function setWidth(px: number) {
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: px,
  });
  act(() => listeners.forEach((fn) => fn()));
}

function Probe() {
  const { isMobile, openMobile, setOpenMobile } = useSidebar();
  return (
    <button type="button" onClick={() => setOpenMobile(true)}>
      {isMobile ? "phone" : "desktop"}:{openMobile ? "open" : "closed"}
    </button>
  );
}

afterEach(() => {
  window.matchMedia = realMatchMedia;
  listeners.clear();
});

it("closes the phone nav sheet when the layout leaves the phone width", () => {
  window.matchMedia = ((query: string) => ({
    matches: false,
    media: query,
    onchange: null,
    addListener: () => {},
    removeListener: () => {},
    addEventListener: (_: string, fn: () => void) => listeners.add(fn),
    removeEventListener: (_: string, fn: () => void) => listeners.delete(fn),
    dispatchEvent: () => false,
  })) as unknown as typeof window.matchMedia;
  Object.defineProperty(window, "innerWidth", {
    configurable: true,
    value: 669,
  });
  render(
    <AppSidebarProvider>
      <Probe />
    </AppSidebarProvider>,
  );
  const probe = screen.getByRole("button");
  expect(probe.textContent).toBe("phone:closed");
  act(() => probe.click());
  expect(probe.textContent).toBe("phone:open");

  setWidth(951); // unfolded, on its side
  expect(probe.textContent).toBe("desktop:closed");
  setWidth(669); // upright again: the sheet stays closed
  expect(probe.textContent).toBe("phone:closed");
});
