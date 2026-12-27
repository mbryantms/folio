import { describe, expect, it } from "vitest";

import {
  pageWallKeyTarget,
  pageWallSets,
  type TileBox,
} from "@/lib/reader/page-wall-grid";

describe("pageWallSets", () => {
  const sets = pageWallSets({
    totalPages: 6,
    lastVisible: 2,
    isMarked: (i) => i === 1 || i === 4,
    isSpread: (i) => i === 3,
  });

  it("keeps reading order and splits by filter", () => {
    expect(sets.all).toEqual([0, 1, 2, 3, 4, 5]);
    expect(sets.marked).toEqual([1, 4]);
    expect(sets.spreads).toEqual([3]);
  });

  it("counts ahead from the last page on screen", () => {
    expect(sets.ahead).toEqual([3, 4, 5]);
  });
});

describe("pageWallKeyTarget", () => {
  // Three columns; tile 3 is a double-width spread:
  //   0 1 2
  //   3 3 4
  //   5
  const box = (col: number, row: number, span = 1): TileBox => ({
    left: col * 100,
    top: row * 150,
    width: span * 100,
  });
  const boxes = [
    box(0, 0),
    box(1, 0),
    box(2, 0),
    box(0, 1, 2),
    box(2, 1),
    box(0, 2),
  ];

  it("steps left and right, stopping at the ends", () => {
    expect(pageWallKeyTarget("ArrowRight", 1, boxes, false)).toBe(2);
    expect(pageWallKeyTarget("ArrowLeft", 0, boxes, false)).toBe(0);
    expect(pageWallKeyTarget("ArrowRight", 5, boxes, false)).toBe(5);
  });

  it("flips left and right in RTL", () => {
    expect(pageWallKeyTarget("ArrowLeft", 1, boxes, true)).toBe(2);
    expect(pageWallKeyTarget("ArrowRight", 1, boxes, true)).toBe(0);
  });

  it("moves up and down to the nearest tile, across spreads", () => {
    expect(pageWallKeyTarget("ArrowDown", 2, boxes, false)).toBe(4);
    expect(pageWallKeyTarget("ArrowDown", 0, boxes, false)).toBe(3);
    expect(pageWallKeyTarget("ArrowUp", 4, boxes, false)).toBe(2);
    expect(pageWallKeyTarget("ArrowDown", 4, boxes, false)).toBe(5);
    expect(pageWallKeyTarget("ArrowUp", 1, boxes, false)).toBe(1);
    expect(pageWallKeyTarget("ArrowDown", 5, boxes, false)).toBe(5);
  });

  it("goes to the ends and leaves other keys alone", () => {
    expect(pageWallKeyTarget("Home", 4, boxes, false)).toBe(0);
    expect(pageWallKeyTarget("End", 0, boxes, false)).toBe(5);
    expect(pageWallKeyTarget("Enter", 0, boxes, false)).toBeNull();
  });
});
