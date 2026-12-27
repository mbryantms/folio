// @vitest-environment jsdom
/**
 * Webtoon scroll position ↔ `currentPage`. A jump's smooth scroll takes the
 * browser well over a second and sweeps every page in between; none of those
 * may reach `setPage`, or the counter shows the wrong page and a second
 * `scrollIntoView` can strand the reader on it.
 */
import { act, cleanup, render } from "@testing-library/react";
import { useRef, useState } from "react";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";

import { useWebtoonPageTracking } from "@/lib/reader/use-webtoon-page-tracking";

const PAGES = 60;
const PAGE_H = 1200;
const VIEW_H = 800;
const MAX_Y = PAGES * PAGE_H - VIEW_H;

let ioCallback: IntersectionObserverCallback;
let slots: HTMLElement[];
let scrollIntoView: ReturnType<typeof vi.fn>;
let jumpTo: (page: number) => void;
let reported: number[];

function setY(y: number) {
  Object.defineProperty(window, "scrollY", { value: y, configurable: true });
}

/** Scroll to `y`: the scroll event, then the observer's visible ratios. */
function scrollTo(y: number, { observe = true } = {}) {
  act(() => {
    setY(y);
    window.dispatchEvent(new Event("scroll"));
    if (observe) notify();
  });
}

function notify() {
  const entries = slots.map((target, i) => {
    const top = i * PAGE_H - window.scrollY;
    const visible = Math.min(top + PAGE_H, VIEW_H) - Math.max(top, 0);
    return { target, intersectionRatio: Math.max(0, visible) / PAGE_H };
  });
  ioCallback(
    entries as unknown as IntersectionObserverEntry[],
    {} as IntersectionObserver,
  );
}

const scrollEnd = () =>
  act(() => void window.dispatchEvent(new Event("scrollend")));

function Harness() {
  const containerRef = useRef<HTMLDivElement>(null);
  const [page, setPageState] = useState(0);
  const [setPage] = useState(() => (p: number) => {
    reported.push(p + 1);
    setPageState(p);
  });
  // eslint-disable-next-line react-hooks/globals -- test handle
  jumpTo = (n) => setPageState(n - 1);
  useWebtoonPageTracking({
    containerRef,
    issueId: "i1",
    totalPages: PAGES,
    currentPage: page,
    setPage,
  });
  return (
    <div ref={containerRef}>
      <output>{page + 1}</output>
      {Array.from({ length: PAGES }, (_, i) => (
        <div key={i} data-page-idx={i} />
      ))}
    </div>
  );
}

const counter = () => document.querySelector("output")!.textContent;

beforeEach(() => {
  vi.useFakeTimers();
  reported = [];
  scrollIntoView = vi.fn();
  vi.stubGlobal(
    "IntersectionObserver",
    class {
      constructor(cb: IntersectionObserverCallback) {
        ioCallback = cb;
      }
      observe() {}
      disconnect() {}
    },
  );
  Object.defineProperty(window, "onscrollend", {
    value: null,
    configurable: true,
  });
  Object.defineProperty(window, "innerHeight", {
    value: VIEW_H,
    configurable: true,
  });
  Object.defineProperty(document.documentElement, "scrollHeight", {
    value: PAGES * PAGE_H,
    configurable: true,
  });
  Element.prototype.scrollIntoView = scrollIntoView as never;
  setY(0);
  vi.spyOn(Element.prototype, "getBoundingClientRect").mockImplementation(
    function (this: Element) {
      const i = Number((this as HTMLElement).dataset.pageIdx ?? 0);
      return { top: i * PAGE_H - window.scrollY } as DOMRect;
    },
  );
  render(<Harness />);
  slots = Array.from(document.querySelectorAll<HTMLElement>("[data-page-idx]"));
  act(notify);
  scrollIntoView.mockClear();
  reported = [];
});

afterEach(() => {
  cleanup();
  vi.useRealTimers();
  vi.unstubAllGlobals();
  vi.restoreAllMocks();
});

describe("useWebtoonPageTracking", () => {
  it("reports the most visible page while the reader scrolls", () => {
    scrollTo(PAGE_H * 4);
    expect(counter()).toBe("5");
    scrollTo(PAGE_H * 2);
    expect(counter()).toBe("3");
    expect(scrollIntoView).not.toHaveBeenCalled();
  });

  it("keeps the jump target for as long as the scroll takes", () => {
    act(() => jumpTo(30));
    expect(scrollIntoView).toHaveBeenCalledTimes(1);
    // 29 pages at 60 ms each: far longer than any fixed mute window.
    for (let p = 1; p <= 28; p++) {
      act(() => void vi.advanceTimersByTime(60));
      scrollTo(p * PAGE_H + 400);
    }
    expect(counter()).toBe("30");
    // The last frame's observer callback lands after `scrollend`.
    scrollTo(29 * PAGE_H, { observe: false });
    scrollEnd();
    act(notify);
    expect(counter()).toBe("30");
    expect(reported).toEqual([]);
    expect(scrollIntoView).toHaveBeenCalledTimes(1);

    // Tracking resumes as soon as the reader scrolls on.
    scrollTo(30 * PAGE_H);
    expect(counter()).toBe("31");
  });

  it("keeps a target the document is too short to bring to the top", () => {
    act(() => jumpTo(60));
    scrollTo(MAX_Y);
    scrollEnd();
    act(notify);
    expect(counter()).toBe("60");
  });

  it("shows the real page when the reader interrupts a jump", () => {
    act(() => jumpTo(30));
    scrollTo(PAGE_H * 9);
    act(() => void window.dispatchEvent(new Event("wheel")));
    expect(counter()).toBe("10");
    scrollTo(PAGE_H * 10);
    expect(counter()).toBe("11");
    expect(scrollIntoView).toHaveBeenCalledTimes(1);
  });

  it("does not stay muted when no scrollend arrives", () => {
    act(() => jumpTo(30));
    scrollTo(PAGE_H * 9);
    act(() => void vi.advanceTimersByTime(1000));
    expect(counter()).toBe("10");
  });
});
