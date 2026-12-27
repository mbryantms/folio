/** "Back to page N" after a jump (`lib/reader/jump-back.ts`). */
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { isJump, useJumpBack } from "@/lib/reader/jump-back";

const st = useJumpBack.getState;

beforeEach(() => {
  vi.useFakeTimers();
  st().clear();
});
afterEach(() => vi.useRealTimers());

describe("isJump", () => {
  it("is more than one page past what is on screen", () => {
    expect(isJump([5], 6)).toBe(false);
    expect(isJump([5], 4)).toBe(false);
    expect(isJump([5], 7)).toBe(true);
    expect(isJump([5, 6], 7)).toBe(false);
    expect(isJump([5, 6], 8)).toBe(true);
    expect(isJump([5, 6], 3)).toBe(true);
  });
});

describe("jump back", () => {
  it("lasts for two page turns and goes on the third", () => {
    st().noteJump(3, 20);
    st().notePage(20, false); // landing is not a turn
    st().notePage(21, false);
    st().notePage(22, false);
    expect(st().from).toBe(3);
    st().notePage(23, false);
    expect(st().from).toBeNull();
  });

  it("keeps the first page across several jumps in a row", () => {
    st().noteJump(3, 20);
    st().noteJump(20, 12);
    expect(st().from).toBe(3);
  });

  it("goes when the reader is back, by a jump or by turning", () => {
    st().noteJump(3, 20);
    st().noteJump(20, 3);
    expect(st().from).toBeNull();
    st().noteJump(3, 5);
    st().notePage(4, false);
    st().notePage(3, false);
    expect(st().from).toBeNull();
  });

  it("ignores the pages a webtoon jump scrolls past", () => {
    st().noteJump(3, 20);
    for (const page of [8, 12, 16, 20]) st().notePage(page, true);
    expect(st().from).toBe(3);
    vi.advanceTimersByTime(3000);
    for (const page of [21, 22, 23]) st().notePage(page, true);
    expect(st().from).toBeNull();
  });
});
