// @vitest-environment jsdom
/**
 * Hydrated render tests for the reader chrome: the page-jump control, the
 * settings popover and the marker menu, wired to the real zustand store.
 * These are the interactions a React / Radix / TanStack bump is most
 * likely to break silently — the store logic itself is covered in
 * tests/reader/store-chrome.test.ts.
 */
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
} from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

const push = vi.fn();
vi.mock("next/navigation", () => ({
  useRouter: () => ({ push, refresh: vi.fn() }),
  // `useMe` (the chrome's keybind hints) reads the pathname.
  usePathname: () => "/read/s/issue-1",
}));
vi.mock("next/link", () => ({
  default: ({ children, href }: { children: React.ReactNode; href: string }) =>
    React.createElement("a", { href }, children),
}));
vi.mock("sonner", () => ({
  toast: Object.assign(vi.fn(), {
    success: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
  }),
}));

import { ReaderChrome } from "@/app/[locale]/read/[seriesSlug]/[issueSlug]/ReaderChrome";
import { usePageWall } from "@/lib/reader/page-wall";
import { useReaderStore } from "@/lib/reader/store";

function resetStore(
  overrides: Partial<ReturnType<typeof useReaderStore.getState>> = {},
) {
  useReaderStore.setState({
    issueId: "issue-1",
    seriesId: "series-1",
    currentPage: 0,
    totalPages: 20,
    chromeVisible: true,
    chromeAutoHide: false,
    chromePinned: false,
    pendingMarker: null,
    markerMode: "off",
    ...overrides,
  } as never);
}

function renderChrome(
  props: Partial<React.ComponentProps<typeof ReaderChrome>> = {},
) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  return render(
    <QueryClientProvider client={qc}>
      <ReaderChrome
        seriesId="series-1"
        issueId="issue-1"
        exitUrl="/series/s/issue-1"
        totalPages={20}
        progressCurrent={0}
        progressTotal={20}
        {...props}
      />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  resetStore();
  // The bookmark/favorite buttons query /api/me/issues/:id/markers on mount.
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => ({
      ok: true,
      status: 200,
      headers: new Headers({ "content-type": "application/json" }),
      json: async () => ({ items: [] }),
      text: async () => '{"items":[]}',
    })),
  );
});
afterEach(() => {
  vi.unstubAllGlobals();
  push.mockReset();
});

describe("ReaderChrome (jsdom)", () => {
  it("mounts open when chromeVisible is set and exits via the router", async () => {
    renderChrome();
    const exit = await screen.findByRole("button", { name: "Exit reader" });
    // The chrome flips data-state after its first animation frame.
    await waitFor(() =>
      expect(exit.closest("header")?.getAttribute("data-state")).toBe("open"),
    );
    fireEvent.click(exit);
    expect(push).toHaveBeenCalledWith("/series/s/issue-1");
  });

  it("page indicator: click → number input → Enter commits a clamped page to the store", async () => {
    renderChrome();
    const indicator = await screen.findByRole("button", {
      name: "Page 1 / 20; click to jump",
    });
    fireEvent.click(indicator);
    const input = (await screen.findByLabelText(
      "Jump to page (1–20)",
    )) as HTMLInputElement;
    expect(useReaderStore.getState().chromePinned).toBe(true);

    fireEvent.change(input, { target: { value: "7" } });
    fireEvent.keyDown(input, { key: "Enter" });
    expect(useReaderStore.getState().currentPage).toBe(6);
    expect(useReaderStore.getState().chromePinned).toBe(false);

    // Escape cancels without touching the page.
    fireEvent.click(
      await screen.findByRole("button", {
        name: "Page 7 / 20; click to jump",
      }),
    );
    const again = (await screen.findByLabelText(
      "Jump to page (1–20)",
    )) as HTMLInputElement;
    fireEvent.change(again, { target: { value: "3" } });
    fireEvent.keyDown(again, { key: "Escape" });
    expect(useReaderStore.getState().currentPage).toBe(6);
  });

  it("settings gear opens the reader-settings popover and pins the chrome", async () => {
    renderChrome();
    fireEvent.click(
      await screen.findByRole("button", { name: "Reader settings" }),
    );
    const dialog = await screen.findByRole("dialog");
    expect(dialog).toBeTruthy();
    // The settings body is a lazy chunk (WP-4.4) — it lands a tick later.
    expect(
      await screen.findByRole("group", { name: "View mode" }),
    ).toBeTruthy();
    expect(
      screen.getByRole("group", { name: "Reading direction" }),
    ).toBeTruthy();
    expect(useReaderStore.getState().chromePinned).toBe(true);
  });

  it("marker menu → Add note seeds a pending note on the current page", async () => {
    resetStore({ currentPage: 4 });
    renderChrome();
    const trigger = await screen.findByRole("button", { name: "Marker tools" });
    // A keyboard user can only press Enter on a focused trigger. Firing the
    // key on an unfocused button used to pass by accident: the previous test
    // unmounts with focus inside its popover, and jsdom < 30.1 kept a stale
    // activeElement pointing at that detached node. jsdom 30.1 resolves
    // activeElement to <body> after the removal (browser behaviour), and
    // Radix's focus-scope then reads the menu's auto-focus as focus leaving
    // an outside element and dismisses the menu on open.
    await act(async () => {
      trigger.focus();
      fireEvent.keyDown(trigger, { key: "Enter" });
    });
    const item = await screen.findByRole("menuitem", { name: /add note/i });
    // The bound key (default `n`) rides along as a keycap hint.
    expect(item.querySelector('[data-slot="kbd"]')?.textContent).toBe("N");
    await act(async () => {
      fireEvent.click(item);
    });
    expect(useReaderStore.getState().pendingMarker).toEqual({
      kind: "note",
      page_index: 4,
      region: null,
      selection: null,
      body: "",
      is_favorite: false,
      tags: [],
    });
  });

  it("below 640px collapses marker tools, page text and the markers list into one More menu", async () => {
    // Seven 36px buttons plus the page counter overflowed a 390pt iPhone
    // (the counter wrapped onto three lines). jsdom's matchMedia stub
    // always answers false, so force the phone query here.
    const original = window.matchMedia;
    window.matchMedia = (query: string) =>
      ({
        matches: query === "(max-width: 639px)",
        media: query,
        onchange: null,
        addEventListener() {},
        removeEventListener() {},
        addListener() {},
        removeListener() {},
        dispatchEvent: () => false,
      }) as MediaQueryList;
    try {
      resetStore({ currentPage: 4 });
      renderChrome({ incognito: true });
      const more = await screen.findByRole("button", {
        name: "More reader tools",
      });
      expect(screen.queryByRole("button", { name: "Marker tools" })).toBeNull();
      expect(screen.queryByRole("button", { name: /page text/ })).toBeNull();
      expect(screen.queryByRole("button", { name: /markers/i })).toBeNull();
      // No room beside the incognito chip: All pages is in the menu.
      expect(screen.queryByRole("button", { name: "All pages" })).toBeNull();
      // Still in the bar: exit, page counter, bookmark, favourite, settings.
      for (const name of [
        "Exit reader",
        "Bookmark this page",
        "Favorite this page",
        "Reader settings",
      ]) {
        expect(screen.getByRole("button", { name })).toBeTruthy();
      }
      // The incognito word is still announced, just not painted.
      expect(screen.getByText("Incognito").className).toContain("sr-only");
      expect(more.classList.contains("folio-tap")).toBe(true);
      // The More menu carries the marker tools: Add note still seeds a note.
      await act(async () => {
        more.focus();
        fireEvent.keyDown(more, { key: "Enter" });
      });
      const note = await screen.findByRole("menuitem", { name: /add note/i });
      expect(
        await screen.findByRole("menuitem", { name: /show page text/i }),
      ).toBeTruthy();
      expect(
        await screen.findByRole("menuitem", { name: "All pages" }),
      ).toBeTruthy();
      await act(async () => {
        fireEvent.click(note);
      });
      expect(useReaderStore.getState().pendingMarker?.page_index).toBe(4);
    } finally {
      window.matchMedia = original;
    }
  });

  it("All pages opens the page wall on the current page", async () => {
    // One reply that fits both queries the wall makes.
    const body = {
      items: [],
      shift_pairing: false,
      spread_pages: [],
      single_pages: [],
    };
    vi.stubGlobal(
      "fetch",
      vi.fn(async () => ({
        ok: true,
        status: 200,
        headers: new Headers({ "content-type": "application/json" }),
        json: async () => body,
        text: async () => JSON.stringify(body),
      })),
    );
    resetStore({ currentPage: 4 });
    const { unmount } = renderChrome();
    fireEvent.click(await screen.findByRole("button", { name: "All pages" }));
    expect(
      await screen.findByRole("dialog", { name: "All pages" }),
    ).toBeTruthy();
    expect(
      await screen.findByRole("button", { name: "Page 5 · here" }),
    ).toBeTruthy();
    // Leaving the reader resets the flag, so the next issue opens clean.
    unmount();
    expect(usePageWall.getState().open).toBe(false);
  });

  it("renders the incognito chip only when asked", async () => {
    const { unmount } = renderChrome({ incognito: true });
    expect(await screen.findByText("Incognito")).toBeTruthy();
    unmount();
    renderChrome();
    await screen.findByRole("button", { name: "Exit reader" });
    expect(screen.queryByText("Incognito")).toBeNull();
  });

  it("every header control carries the shared touch tap area (folio-tap)", async () => {
    // jsdom cannot evaluate `(pointer: coarse)` or measure the 44px
    // `::after`; this guards the hook (docs/dev/phone-layout.md rule 9).
    const { container } = renderChrome();
    const bookmark = await screen.findByRole("button", {
      name: "Bookmark this page",
    });
    const buttons = [...container.querySelectorAll("header button")];
    const names = buttons.map((b) => b.getAttribute("aria-label"));
    for (const name of [
      "Exit reader",
      "Page 1 / 20; click to jump",
      "Bookmark this page",
      "Favorite this page",
      "All pages",
      "Marker tools",
      "Show page text",
      "Show markers in this issue",
      "Reader settings",
    ]) {
      expect(names).toContain(name);
    }
    for (const b of buttons) {
      expect(b.classList.contains("folio-tap")).toBe(true);
      // The visible 36px box is unchanged: no touch-only size floor.
      expect(b.className).not.toMatch(/pointer-coarse:(?:h|w|size|min)-/);
    }
    // The icon row's gap is 4px: each tap area reaches 2px into it so
    // neighbours meet in the middle instead of overlapping.
    expect(bookmark.parentElement?.className).toContain("[--folio-tap-x:2px]");
    expect(bookmark.parentElement?.className).toMatch(/\bgap-1\b/);
  });
});
