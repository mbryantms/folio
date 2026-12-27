/** Loading thumbnails ahead of the page line (`lib/reader/page-thumbs.ts`). */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { nearestPage, PageThumbs } from "@/lib/reader/page-thumbs";

class FakeImage {
  static made: FakeImage[] = [];
  src = "";
  onload = () => {};
  onerror = () => {};
  constructor() {
    FakeImage.made.push(this);
  }
}
const asked = () => FakeImage.made.map((i) => Number(i.src));

beforeEach(() => {
  FakeImage.made = [];
  vi.stubGlobal("Image", FakeImage);
  vi.useFakeTimers();
});
afterEach(() => {
  vi.unstubAllGlobals();
  vi.useRealTimers();
});

describe("nearestPage", () => {
  it("works outward and stays inside the issue and the reach", () => {
    const seen = new Set<number>();
    const order: number[] = [];
    for (;;) {
      const p = nearestPage(1, 10, 3, (n) => seen.has(n));
      if (p === null) break;
      seen.add(p);
      order.push(p);
    }
    expect(order).toEqual([1, 2, 0, 3, 4]);
  });
});

describe("PageThumbs", () => {
  it("loads nearest first, a few at a time, and follows the pointer", () => {
    const thumbs = new PageThumbs(String, 100);
    thumbs.aim(10, 100, 2);
    expect(asked()).toEqual([10, 11]);
    thumbs.aim(50, 100, 2);
    FakeImage.made[0]!.onload();
    expect(thumbs.loaded().has(10)).toBe(true);
    expect(asked()).toEqual([10, 11, 50]);
  });

  it("asks again for a thumbnail that was not ready, then gives up", () => {
    const thumbs = new PageThumbs(String, 1);
    thumbs.aim(0, 1, 1);
    for (let i = 0; i < 10; i += 1) {
      FakeImage.made.at(-1)!.onerror();
      vi.advanceTimersByTime(10_000);
    }
    expect(asked()).toHaveLength(5);
    expect(thumbs.loaded().has(0)).toBe(false);
  });

  it("stops when paused", () => {
    const thumbs = new PageThumbs(String, 100);
    thumbs.aim(0, 100, 1);
    thumbs.pause();
    FakeImage.made[0]!.onload();
    expect(asked()).toEqual([0]);
  });
});
