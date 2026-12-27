// @vitest-environment jsdom
/**
 * The reader's page line and the "Back to page" button: mouse, touch and
 * keyboard, right-to-left, long issues, and when the line is on screen.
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

import { BackToPage } from "@/app/[locale]/read/[seriesSlug]/[issueSlug]/BackToPage";
import { EdgeLine } from "@/app/[locale]/read/[seriesSlug]/[issueSlug]/EdgeLine";
import { useJumpBack } from "@/lib/reader/jump-back";
import { usePageWall } from "@/lib/reader/page-wall";
import { useReaderStore } from "@/lib/reader/store";
import { SWIPE_IGNORE_ATTR } from "@/lib/reader/use-swipe";

const WIDTH = 1000;
const onHold = vi.fn();

beforeEach(() => {
  onHold.mockClear();
  // Every element is the line's box: x 0–1000, y 700–724.
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockReturnValue({
    left: 0,
    right: WIDTH,
    width: WIDTH,
    top: 700,
    bottom: 724,
    height: 24,
    x: 0,
    y: 700,
    toJSON: () => ({}),
  });
  vi.stubGlobal(
    "fetch",
    vi.fn(async () => {
      const body = {
        items: [
          { id: "m1", page_index: 1, kind: "bookmark", is_favorite: false },
        ],
      };
      return {
        ok: true,
        status: 200,
        headers: new Headers({ "content-type": "application/json" }),
        json: async () => body,
        text: async () => JSON.stringify(body),
      };
    }),
  );
  useReaderStore.setState({
    issueId: "issue-1",
    totalPages: 11,
    currentPage: 2,
    viewMode: "single",
    pageLine: "controls",
    chromeVisible: true,
    markerMode: "idle",
    markersHidden: false,
  });
});

afterEach(() => {
  act(() => {
    useJumpBack.getState().clear();
    usePageWall.getState().setOpen(false);
  });
  vi.restoreAllMocks();
  vi.unstubAllGlobals();
});

function Harness({
  totalPages = 11,
  direction = "ltr",
  visible,
}: {
  totalPages?: number;
  direction?: "ltr" | "rtl";
  visible?: number[];
}) {
  const page = useReaderStore((s) => s.currentPage);
  return (
    <>
      <BackToPage />
      <EdgeLine
        issueId="issue-1"
        totalPages={totalPages}
        visiblePages={visible ?? [page]}
        direction={direction}
        urlVersion="v1"
        onHold={onHold}
      />
    </>
  );
}

async function renderLine(props: React.ComponentProps<typeof Harness> = {}) {
  const qc = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={qc}>
      <Harness {...props} />
    </QueryClientProvider>,
  );
  return screen.findByRole("slider", { name: "Page" });
}

const page = () => useReaderStore.getState().currentPage;
const touch = { pointerId: 1, pointerType: "touch", button: 0 };
const mouse = { pointerId: 1, pointerType: "mouse", button: 0 };

describe("EdgeLine", () => {
  it("draws one tick per page and says where you are", async () => {
    const slider = await renderLine();
    expect(slider.getAttribute("aria-valuetext")).toBe("Page 3 of 11");
    const marks = slider.querySelector('[data-marks="ticks"]')!;
    expect(marks).not.toBeNull();
    expect(marks.querySelectorAll("[data-here]")).toHaveLength(1);
    await waitFor(() =>
      expect(marks.querySelector('[data-marker-page="1"]')).not.toBeNull(),
    );
  });

  it("lights both halves of a spread", async () => {
    const slider = await renderLine({ visible: [3, 4] });
    expect(slider.getAttribute("aria-valuetext")).toBe("Pages 4–5 of 11");
    expect(slider.querySelectorAll("[data-here]")).toHaveLength(2);
  });

  it("becomes a bar when an issue is too long for ticks", async () => {
    const slider = await renderLine({ totalPages: 600 });
    expect(slider.querySelector('[data-marks="bar"]')).not.toBeNull();
    expect(slider.querySelectorAll("[data-here]")).toHaveLength(1);
  });

  it("drags with the preview and turns only on release", async () => {
    const slider = await renderLine();
    fireEvent.pointerDown(slider, { ...touch, clientX: 200, clientY: 710 });
    expect(onHold).toHaveBeenLastCalledWith(true);
    fireEvent.pointerMove(slider, { ...touch, clientX: 800, clientY: 710 });
    expect(screen.getByTestId("page-line-preview").textContent).toContain(
      "9 / 11",
    );
    expect(page()).toBe(2);
    fireEvent.pointerUp(slider, { ...touch, clientX: 800, clientY: 710 });
    expect(page()).toBe(8);
    expect(onHold).toHaveBeenLastCalledWith(false);
    expect(screen.queryByTestId("page-line-preview")).toBeNull();
  });

  it("scrubs slower with the finger raised", async () => {
    const slider = await renderLine();
    fireEvent.pointerDown(slider, { ...touch, clientX: 200, clientY: 710 });
    fireEvent.pointerMove(slider, { ...touch, clientX: 700, clientY: 500 });
    fireEvent.pointerUp(slider, { ...touch, clientX: 700, clientY: 500 });
    // 500px at the slowest rate is under one page of 100px.
    expect(page()).toBe(3);
  });

  it("a stray quick touch does not jump, a held one does", async () => {
    const slider = await renderLine();
    const now = vi.spyOn(Date, "now").mockReturnValue(1000);
    fireEvent.pointerDown(slider, { ...touch, clientX: 900, clientY: 710 });
    now.mockReturnValue(1080);
    fireEvent.pointerUp(slider, { ...touch, clientX: 900, clientY: 710 });
    expect(page()).toBe(2);
    fireEvent.pointerDown(slider, { ...touch, clientX: 900, clientY: 710 });
    now.mockReturnValue(1500);
    fireEvent.pointerUp(slider, { ...touch, clientX: 900, clientY: 710 });
    expect(page()).toBe(9);
  });

  it("a click jumps at once; a cancelled drag does nothing", async () => {
    const slider = await renderLine();
    fireEvent.pointerDown(slider, { ...mouse, clientX: 500, clientY: 710 });
    fireEvent.pointerUp(slider, { ...mouse, clientX: 500, clientY: 710 });
    expect(page()).toBe(5);
    fireEvent.pointerDown(slider, { ...touch, clientX: 0, clientY: 710 });
    fireEvent.pointerMove(slider, { ...touch, clientX: 900, clientY: 710 });
    fireEvent.pointerCancel(slider, { ...touch });
    expect(page()).toBe(5);
    expect(onHold).toHaveBeenLastCalledWith(false);
  });

  it("previews on mouse hover until the pointer leaves", async () => {
    const slider = await renderLine();
    fireEvent.pointerMove(slider, { ...mouse, clientX: 1000, clientY: 710 });
    const preview = screen.getByTestId("page-line-preview");
    expect(preview.textContent).toContain("11 / 11");
    // The last page has no pages after it.
    expect(
      preview.querySelectorAll(":scope > span.absolute.w-20"),
    ).toHaveLength(3);
    // Only the page itself loads until the pointer rests.
    expect(preview.querySelectorAll("img")).toHaveLength(1);
    await waitFor(() =>
      expect(preview.querySelectorAll("img")).toHaveLength(3),
    );
    fireEvent.pointerLeave(slider, { ...mouse });
    expect(screen.queryByTestId("page-line-preview")).toBeNull();
    expect(page()).toBe(2);
  });

  it("runs right to left in RTL", async () => {
    const slider = await renderLine({ direction: "rtl" });
    fireEvent.pointerDown(slider, { ...mouse, clientX: 100, clientY: 710 });
    fireEvent.pointerUp(slider, { ...mouse, clientX: 100, clientY: 710 });
    expect(page()).toBe(9);
    fireEvent.keyDown(slider, { key: "ArrowRight" });
    expect(page()).toBe(8);
  });

  it("works from the keyboard and holds the controls while focused", async () => {
    const slider = await renderLine();
    fireEvent.focus(slider);
    expect(onHold).toHaveBeenLastCalledWith(true);
    fireEvent.keyDown(slider, { key: "End" });
    expect(page()).toBe(10);
    fireEvent.keyDown(slider, { key: "ArrowLeft" });
    expect(page()).toBe(9);
    fireEvent.blur(slider);
    expect(onHold).toHaveBeenLastCalledWith(false);
  });

  it("follows the controls, or stays when set to always", async () => {
    await renderLine();
    const line = screen.getByTestId("page-line");
    await waitFor(() => expect(line.dataset.state).toBe("open"));
    act(() => useReaderStore.setState({ chromeVisible: false }));
    expect(line.dataset.state).toBe("closed");
    expect(line.hasAttribute("inert")).toBe(true);
    act(() => useReaderStore.setState({ pageLine: "always" }));
    expect(line.dataset.state).toBe("open");
  });

  it("opts out of the reader's swipe", async () => {
    const slider = await renderLine();
    expect(slider.hasAttribute(SWIPE_IGNORE_ATTR)).toBe(true);
  });
});

describe("BackToPage", () => {
  const back = () => screen.queryByRole("button", { name: /^Back to page/ });

  it("offers the way back after a jump, once", async () => {
    const slider = await renderLine();
    fireEvent.keyDown(slider, { key: "ArrowRight" });
    expect(back()).toBeNull();
    fireEvent.keyDown(slider, { key: "End" });
    expect(back()?.textContent).toBe("Back to page 4");
    fireEvent.click(back()!);
    expect(page()).toBe(3);
    expect(back()).toBeNull();
  });

  it("goes after three page turns", async () => {
    const slider = await renderLine();
    fireEvent.keyDown(slider, { key: "End" });
    for (const p of [9, 8]) act(() => useReaderStore.getState().setPage(p));
    expect(back()).not.toBeNull();
    act(() => useReaderStore.getState().setPage(7));
    expect(back()).toBeNull();
  });

  it("goes with the issue, and hides behind the wall and marker tools", async () => {
    const slider = await renderLine();
    fireEvent.keyDown(slider, { key: "End" });
    act(() => usePageWall.getState().setOpen(true));
    expect(back()).toBeNull();
    act(() => usePageWall.getState().setOpen(false));
    act(() => useReaderStore.setState({ markerMode: "select-rect" } as never));
    expect(back()).toBeNull();
    act(() => useReaderStore.setState({ markerMode: "idle" }));
    expect(back()).not.toBeNull();
    act(() => useReaderStore.setState({ issueId: "issue-2" }));
    expect(back()).toBeNull();
  });
});
