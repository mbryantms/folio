// @vitest-environment jsdom
/**
 * The reader's page wall: opening on the current page, jumping, filters,
 * RTL, the spread pill, Esc order and where focus goes on close.
 */
import * as React from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import {
  act,
  fireEvent,
  render,
  screen,
  waitFor,
  within,
} from "@testing-library/react";
import { QueryClient, QueryClientProvider } from "@tanstack/react-query";

vi.mock("sonner", () => ({
  toast: Object.assign(vi.fn(), {
    success: vi.fn(),
    error: vi.fn(),
    info: vi.fn(),
  }),
}));

import { PageWall } from "@/app/[locale]/read/[seriesSlug]/[issueSlug]/PageWall";
import type { PageInfo } from "@/lib/api/types";
import { PAGE_WALL_OPENER_ATTR, usePageWall } from "@/lib/reader/page-wall";
import { useReaderStore } from "@/lib/reader/store";

type Call = { method: string; body: unknown };
let calls: Call[] = [];

function jsonResponse(body: unknown) {
  return {
    ok: true,
    status: 200,
    headers: new Headers({ "content-type": "application/json" }),
    json: async () => body,
    text: async () => JSON.stringify(body),
  };
}

beforeEach(() => {
  calls = [];
  vi.stubGlobal(
    "fetch",
    vi.fn(async (input: RequestInfo | URL, init?: RequestInit) => {
      const method = init?.method ?? "GET";
      const body = init?.body ? JSON.parse(String(init.body)) : undefined;
      calls.push({ method, body });
      if (String(input).includes("/page-overrides")) {
        return jsonResponse({
          issue_id: "issue-1",
          shift_pairing: false,
          spread_pages: [],
          single_pages: [],
          updated_at: null,
          ...(body as object | undefined),
        });
      }
      return jsonResponse({
        items: [
          { id: "m1", page_index: 1, kind: "bookmark", is_favorite: false },
          { id: "m2", page_index: 4, kind: "note", is_favorite: true },
        ],
      });
    }),
  );
});

afterEach(() => {
  act(() => usePageWall.getState().setOpen(false));
  vi.unstubAllGlobals();
});

/** Page 4 (index 3) is a double-page spread. */
const PAGES = [{}, {}, {}, { double_page: true }, {}, {}] as PageInfo[];

function renderWall({
  direction = "ltr",
  viewMode = "single",
  markersHidden = false,
  visiblePages = [2],
}: {
  direction?: "ltr" | "rtl";
  viewMode?: "single" | "double";
  markersHidden?: boolean;
  visiblePages?: number[];
} = {}) {
  useReaderStore.setState({
    issueId: "issue-1",
    currentPage: 2,
    totalPages: 6,
    viewMode,
    markersHidden,
    chromePinned: false,
  } as never);
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={qc}>
      <button type="button" {...{ [PAGE_WALL_OPENER_ATTR]: "" }}>
        opener
      </button>
      <PageWall
        issueId="issue-1"
        totalPages={6}
        visiblePages={visiblePages}
        direction={direction}
        pages={PAGES}
        urlVersion={null}
      />
    </QueryClientProvider>,
  );
  act(() => usePageWall.getState().setOpen(true));
}

const grid = () => screen.getByRole("list", { name: "Pages" });
const tileNames = () =>
  within(grid())
    .getAllByRole("button", { name: /^Page \d+/ })
    .filter((b) => !b.hasAttribute("data-spread-mode"))
    .map((b) => b.getAttribute("aria-label"));

describe("PageWall (jsdom)", () => {
  it("opens on the current page and pins the controls", async () => {
    renderWall();
    const here = await screen.findByRole("button", { name: "Page 3 · here" });
    expect(here.getAttribute("aria-current")).toBe("page");
    await waitFor(() => expect(document.activeElement).toBe(here));
    expect(tileNames()).toHaveLength(6);
    expect(useReaderStore.getState().chromePinned).toBe(true);
  });

  it("goes to the chosen page and closes without refocusing the opener", async () => {
    renderWall();
    fireEvent.click(await screen.findByRole("button", { name: /^Page 6/ }));
    expect(useReaderStore.getState().currentPage).toBe(5);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    expect(document.activeElement).not.toBe(screen.getByText("opener"));
    expect(useReaderStore.getState().chromePinned).toBe(false);
  });

  it("Esc closes only the wall and returns focus to the opener", async () => {
    renderWall();
    // The reader keymap ignores strokes another handler has claimed.
    const claimed = vi.fn((e: KeyboardEvent) => e.defaultPrevented);
    window.addEventListener("keydown", claimed);
    fireEvent.keyDown(await screen.findByRole("dialog"), { key: "Escape" });
    window.removeEventListener("keydown", claimed);
    await waitFor(() => expect(screen.queryByRole("dialog")).toBeNull());
    for (const r of claimed.mock.results) expect(r.value).toBe(true);
    expect(useReaderStore.getState().currentPage).toBe(2);
    await waitFor(() =>
      expect(document.activeElement).toBe(screen.getByText("opener")),
    );
  });

  it("filters to pages ahead, marked pages and spreads", async () => {
    renderWall();
    await screen.findByRole("button", { name: "Marked 2" });
    fireEvent.click(screen.getByRole("button", { name: "Marked 2" }));
    expect(tileNames()).toEqual([
      "Page 2, marked: bookmark",
      "Page 5, marked: note, favorite",
    ]);
    fireEvent.click(screen.getByRole("button", { name: "Spreads 1" }));
    expect(tileNames()).toEqual(["Page 4, double-page"]);
    fireEvent.click(screen.getByRole("button", { name: "Ahead 3" }));
    expect(tileNames()).toHaveLength(3);
  });

  it("disables a filter that has no pages", async () => {
    renderWall({ visiblePages: [5] });
    const ahead = await screen.findByRole("button", { name: "Ahead 0" });
    expect((ahead as HTMLButtonElement).disabled).toBe(true);
  });

  it("drops the marker names while markers are hidden", async () => {
    renderWall({ markersHidden: true });
    await screen.findByRole("button", { name: "Marked 2" });
    expect(tileNames().join()).not.toContain("marked:");
  });

  it("lights up both halves of an open spread", async () => {
    renderWall({ viewMode: "double", visiblePages: [1, 2] });
    await screen.findByRole("dialog");
    expect(grid().querySelectorAll('[aria-current="page"]')).toHaveLength(2);
  });

  it("fills from the right and flips the arrows in RTL", async () => {
    renderWall({ direction: "rtl" });
    const here = await screen.findByRole("button", { name: "Page 3 · here" });
    expect(grid().getAttribute("dir")).toBe("rtl");
    fireEvent.keyDown(here, { key: "ArrowLeft" });
    expect(document.activeElement?.getAttribute("aria-label")).toMatch(
      /^Page 4/,
    );
  });

  it("is one tab stop that follows the arrows", async () => {
    renderWall();
    const here = await screen.findByRole("button", { name: "Page 3 · here" });
    fireEvent.keyDown(here, { key: "ArrowRight" });
    const stops = grid().querySelectorAll('button[tabindex="0"]');
    expect(stops).toHaveLength(1);
    expect(stops[0]).toBe(document.activeElement);
  });

  it("offers the pairing pill in double view only, and saves it", async () => {
    renderWall();
    await screen.findByRole("dialog");
    expect(screen.queryByRole("button", { name: /pairing:/ })).toBeNull();
    act(() => useReaderStore.setState({ viewMode: "double" } as never));
    const pill = await screen.findByRole("button", {
      name: /^Page 6 pairing: automatic pairing\./,
    });
    fireEvent.click(pill);
    await screen.findByRole("button", {
      name: /^Page 6 pairing: forced spread/,
    });
    expect(calls.find((c) => c.method === "PUT")?.body).toEqual({
      shift_pairing: false,
      spread_pages: [5],
      single_pages: [],
    });
    // The pill changed the pairing, not the page.
    expect(useReaderStore.getState().currentPage).toBe(2);
    expect(screen.queryByRole("dialog")).not.toBeNull();
  });
});
