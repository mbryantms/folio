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
  const [browsing, setBrowsing] = React.useState(false);
  return (
    <>
      <BackToPage hidden={browsing} />
      <EdgeLine
        issueId="issue-1"
        totalPages={totalPages}
        visiblePages={visible ?? [page]}
        direction={direction}
        urlVersion="v1"
        onHold={onHold}
        onBrowsing={setBrowsing}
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

const button = (name: string) => screen.queryByRole("button", { name });
const browser = () => screen.queryByTestId("page-browser");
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

  it("scrubs slower with the finger raised", async () => {
    const slider = await renderLine();
    fireEvent.pointerDown(slider, { ...touch, clientX: 200, clientY: 710 });
    fireEvent.pointerMove(slider, { ...touch, clientX: 700, clientY: 500 });
    fireEvent.pointerUp(slider, { ...touch, clientX: 700, clientY: 500 });
    // 500px at the slowest rate is under one page of 100px.
    expect(button("Go to page 4")).not.toBeNull();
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
    // The last page has no pages after it, and no tile is ever empty.
    const cards = [...preview.querySelectorAll("[data-page]")];
    expect(cards.map((c) => c.textContent)).toEqual(["9", "10", "11"]);
    expect(cards.at(-1)!.hasAttribute("data-middle")).toBe(true);
    fireEvent.pointerLeave(slider, { ...mouse });
    await waitFor(() =>
      expect(screen.queryByTestId("page-line-preview")).toBeNull(),
    );
    expect(page()).toBe(2);
  });

  it("shows a picture as soon as it loads, without the pointer moving", async () => {
    const made: { src: string; onload: () => void }[] = [];
    vi.stubGlobal(
      "Image",
      class {
        src = "";
        onload = () => {};
        constructor() {
          made.push(this);
        }
      },
    );
    const slider = await renderLine();
    fireEvent.pointerMove(slider, { ...mouse, clientX: 500, clientY: 710 });
    const card = slider.querySelector('[data-page="5"]')!;
    expect(card.querySelector("img")).toBeNull();
    act(() => made.find((i) => i.src.includes("/pages/5/"))!.onload());
    expect(card.querySelector("img")).not.toBeNull();
  });

  it("glides to the next page instead of redrawing the fan", async () => {
    const slider = await renderLine();
    fireEvent.pointerMove(slider, { ...mouse, clientX: 500, clientY: 710 });
    const card = (n: number) =>
      slider.querySelector<HTMLElement>(`[data-page="${n}"]`)!;
    const next = card(6);
    const before = next.style.transform;
    fireEvent.pointerMove(slider, { ...mouse, clientX: 600, clientY: 710 });
    // Same element, not there yet, and in the middle in the end.
    expect(card(6)).toBe(next);
    expect(next.style.transform).toBe(before);
    await waitFor(() => expect(next.style.transform).toContain("scale(1)"));
    expect(next.hasAttribute("data-middle")).toBe(true);
    expect(card(5).style.transform).not.toContain("scale(1)");
  });

  it("browses and clicks from the raised pages too", async () => {
    const slider = await renderLine();
    fireEvent.pointerMove(slider, { ...mouse, clientX: 500, clientY: 710 });
    const reach = screen.getByTestId("page-line-reach");
    fireEvent.pointerMove(reach, { ...mouse, clientX: 800, clientY: 620 });
    expect(screen.getByTestId("page-line-preview").textContent).toContain(
      "9 / 11",
    );
    fireEvent.pointerDown(reach, { ...mouse, clientX: 800, clientY: 620 });
    fireEvent.pointerUp(reach, { ...mouse, clientX: 800, clientY: 620 });
    expect(page()).toBe(8);
    // Out of the way of the page it went to.
    expect(screen.queryByTestId("page-line-preview")).toBeNull();
  });

  it("forgives the mouse straying off for a moment", async () => {
    const slider = await renderLine();
    vi.useFakeTimers();
    try {
      fireEvent.pointerMove(slider, { ...mouse, clientX: 500, clientY: 710 });
      fireEvent.pointerLeave(slider, { ...mouse });
      act(() => void vi.advanceTimersByTime(150));
      fireEvent.pointerMove(slider, { ...mouse, clientX: 510, clientY: 710 });
      act(() => void vi.advanceTimersByTime(1000));
      expect(screen.queryByTestId("page-line-preview")).not.toBeNull();
      fireEvent.pointerLeave(slider, { ...mouse });
      act(() => void vi.advanceTimersByTime(300));
      expect(screen.queryByTestId("page-line-preview")).toBeNull();
    } finally {
      vi.useRealTimers();
    }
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

describe("touch browsing", () => {
  async function scrubTo(x: number, props?: Parameters<typeof renderLine>[0]) {
    const slider = await renderLine(props);
    await waitFor(() =>
      expect(screen.getByTestId("page-line").dataset.state).toBe("open"),
    );
    fireEvent.pointerDown(slider, { ...touch, clientX: 200, clientY: 710 });
    fireEvent.pointerMove(slider, { ...touch, clientX: x, clientY: 710 });
    return slider;
  }
  const lift = (slider: HTMLElement, x: number) =>
    fireEvent.pointerUp(slider, { ...touch, clientX: x, clientY: 710 });

  it("letting go keeps the page and leaves the choice open", async () => {
    const slider = await scrubTo(800);
    expect(browser()?.textContent).toContain("9 / 11");
    // Nothing to press by accident under the lifting finger.
    expect(button("Stay on page 3")).toBeNull();
    lift(slider, 800);
    expect(page()).toBe(2);
    fireEvent.click(button("Stay on page 3")!);
    expect(browser()).toBeNull();
    expect(page()).toBe(2);
    expect(button("Back to page 3")).toBeNull();
  });

  it("goes to the middle page, or to any page tapped", async () => {
    const slider = await scrubTo(800);
    lift(slider, 800);
    fireEvent.click(button("Go to page 9")!);
    expect(page()).toBe(8);
    expect(browser()).toBeNull();
    expect(button("Back to page 3")).not.toBeNull();

    fireEvent.pointerDown(slider, { ...touch, clientX: 500, clientY: 710 });
    // One pill at a time in the same place.
    expect(button("Back to page 3")).toBeNull();
    lift(slider, 500);
    fireEvent.click(button("Page 7")!);
    expect(page()).toBe(6);
  });

  it("closes from the page behind, and with Escape", async () => {
    const slider = await scrubTo(800);
    lift(slider, 800);
    fireEvent.click(screen.getByTestId("page-browser-backdrop"));
    expect(browser()).toBeNull();
    fireEvent.pointerDown(slider, { ...touch, clientX: 500, clientY: 710 });
    lift(slider, 500);
    fireEvent.keyDown(document.body, { key: "Escape" });
    expect(browser()).toBeNull();
    expect(page()).toBe(2);
  });

  it("swipes page by page, and a swipe is not a tap", async () => {
    const slider = await scrubTo(500);
    lift(slider, 500);
    const card = button("Page 6")!;
    fireEvent.pointerDown(card, { ...touch, clientX: 500, clientY: 600 });
    fireEvent.pointerMove(card, { ...touch, clientX: 300, clientY: 600 });
    fireEvent.pointerCancel(card, { ...touch });
    fireEvent.click(card);
    expect(page()).toBe(2);
    // 200px to the left is two pages on.
    expect(button("Go to page 8")).not.toBeNull();
  });

  it("stays open while a webtoon scroll is still moving the page", async () => {
    const slider = await scrubTo(800);
    act(() => useReaderStore.getState().setPage(3));
    lift(slider, 800);
    expect(button("Stay on page 4")).not.toBeNull();
    expect(button("Go to page 9")).not.toBeNull();
  });

  it("goes with the controls and does not come back with them", async () => {
    const slider = await scrubTo(800);
    lift(slider, 800);
    act(() => useReaderStore.setState({ chromeVisible: false }));
    expect(browser()).toBeNull();
    act(() => useReaderStore.setState({ chromeVisible: true }));
    expect(browser()).toBeNull();
  });

  it("names both pages of an open spread", async () => {
    const slider = await scrubTo(800, { visible: [3, 4] });
    lift(slider, 800);
    expect(button("Stay on pages 4–5")).not.toBeNull();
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
