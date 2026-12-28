/**
 * Page line geometry + keys (`lib/reader/scrub.ts`), including the
 * right-to-left line.
 */
import { describe, expect, it } from "vitest";
import {
  fanCard,
  fanCardWidth,
  fanDragPages,
  glideStep,
  scrubAdvance,
  scrubFraction,
  scrubKeyTarget,
  scrubPageAt,
  scrubPageX,
  scrubPreviewLeft,
  scrubRate,
  scrubShowsTicks,
} from "@/lib/reader/scrub";

const rect = { left: 100, width: 1000 };

describe("scrubPageAt", () => {
  it("maps the bar's ends and middle to pages (LTR)", () => {
    expect(scrubPageAt(100, rect, 11, "ltr")).toBe(0);
    expect(scrubPageAt(600, rect, 11, "ltr")).toBe(5);
    expect(scrubPageAt(1100, rect, 11, "ltr")).toBe(10);
  });

  it("clamps pointers past the ends", () => {
    expect(scrubPageAt(-50, rect, 11, "ltr")).toBe(0);
    expect(scrubPageAt(5000, rect, 11, "ltr")).toBe(10);
  });

  it("runs right to left in RTL", () => {
    expect(scrubPageAt(1100, rect, 11, "rtl")).toBe(0);
    expect(scrubPageAt(100, rect, 11, "rtl")).toBe(10);
    expect(scrubPageAt(200, rect, 11, "rtl")).toBe(9);
  });

  it("degenerates to page 0 for single-page issues / empty bars", () => {
    expect(scrubPageAt(500, rect, 1, "ltr")).toBe(0);
    expect(scrubPageAt(500, { left: 0, width: 0 }, 10, "ltr")).toBe(0);
  });
});

describe("scrubFraction / scrubPageX", () => {
  it("round-trips with scrubPageAt", () => {
    for (const dir of ["ltr", "rtl"] as const) {
      for (let p = 0; p < 35; p += 1) {
        const x = rect.left + scrubPageX(p, 35, rect.width, dir);
        expect(scrubPageAt(x, rect, 35, dir)).toBe(p);
      }
    }
  });

  it("puts page 1 at the reading start edge", () => {
    expect(scrubFraction(0, 10)).toBe(0);
    expect(scrubFraction(9, 10)).toBe(1);
    expect(scrubPageX(0, 10, 500, "ltr")).toBe(0);
    expect(scrubPageX(0, 10, 500, "rtl")).toBe(500);
  });
});

describe("scrubPreviewLeft", () => {
  it("centres the card on the knob, kept inside the bar", () => {
    expect(scrubPreviewLeft(500, 100, 1000)).toBe(450);
    expect(scrubPreviewLeft(0, 100, 1000)).toBe(8);
    expect(scrubPreviewLeft(1000, 100, 1000)).toBe(892);
  });
});

describe("scrubKeyTarget", () => {
  const one = (p: number) => ({ first: p, last: p });

  it("steps with arrows and clamps (LTR)", () => {
    expect(scrubKeyTarget("ArrowRight", one(3), 10, "ltr")).toBe(4);
    expect(scrubKeyTarget("ArrowLeft", one(3), 10, "ltr")).toBe(2);
    expect(scrubKeyTarget("ArrowLeft", one(0), 10, "ltr")).toBe(0);
    expect(scrubKeyTarget("ArrowUp", one(9), 10, "ltr")).toBe(9);
  });

  it("flips horizontal arrows in RTL but not vertical ones", () => {
    expect(scrubKeyTarget("ArrowLeft", one(3), 10, "rtl")).toBe(4);
    expect(scrubKeyTarget("ArrowRight", one(3), 10, "rtl")).toBe(2);
    expect(scrubKeyTarget("ArrowUp", one(3), 10, "rtl")).toBe(4);
    expect(scrubKeyTarget("ArrowDown", one(3), 10, "rtl")).toBe(2);
  });

  it("jumps with Home / End / PageUp / PageDown", () => {
    expect(scrubKeyTarget("Home", one(5), 40, "ltr")).toBe(0);
    expect(scrubKeyTarget("End", one(5), 40, "ltr")).toBe(39);
    expect(scrubKeyTarget("PageUp", one(5), 40, "ltr")).toBe(9);
    expect(scrubKeyTarget("PageDown", one(5), 40, "ltr")).toBe(1);
  });

  it("leaves a double-page spread in one press", () => {
    const spread = { first: 3, last: 4 };
    expect(scrubKeyTarget("ArrowRight", spread, 10, "ltr")).toBe(5);
    expect(scrubKeyTarget("ArrowLeft", spread, 10, "ltr")).toBe(2);
  });

  it("ignores other keys", () => {
    expect(scrubKeyTarget("a", one(3), 10, "ltr")).toBeNull();
    expect(scrubKeyTarget("Enter", one(3), 10, "ltr")).toBeNull();
  });
});

describe("scrubShowsTicks", () => {
  it("needs room for a tick per page", () => {
    expect(scrubShowsTicks(24, 366)).toBe(true);
    expect(scrubShowsTicks(200, 366)).toBe(false);
    expect(scrubShowsTicks(200, 1400)).toBe(true);
    expect(scrubShowsTicks(1, 366)).toBe(false);
    // Not measured yet.
    expect(scrubShowsTicks(24, 0)).toBe(false);
  });
});

describe("slowed scrub", () => {
  it("slows as the finger rises", () => {
    expect(scrubRate(-10)).toBe(1);
    expect(scrubRate(59)).toBe(1);
    expect(scrubRate(100)).toBeLessThan(1);
    expect(scrubRate(200)).toBeLessThan(scrubRate(100));
  });

  it("tracks the finger exactly at full rate", () => {
    expect(scrubAdvance(50, 50, 80, 1)).toBe(80);
    expect(scrubAdvance(80, 80, 60, 1)).toBe(60);
  });

  it("falls behind when slowed, then catches up without a leap", () => {
    let pos = scrubAdvance(100, 100, 200, 0.4);
    expect(pos).toBe(140);
    // Back down without sideways travel: nothing moves.
    expect(scrubAdvance(pos, 200, 200, 1)).toBe(140);
    pos = scrubAdvance(pos, 200, 210, 1);
    expect(pos).toBe(160);
    for (let x = 220; x <= 300; x += 10) pos = scrubAdvance(pos, x - 10, x, 1);
    expect(pos).toBe(300);
  });
});

describe("fan", () => {
  it("makes the middle card largest and fades the rest out", () => {
    expect(fanCard(0, 2)).toEqual({
      x: 0,
      scale: 1,
      brightness: 1,
      opacity: 1,
    });
    expect(fanCard(1, 2).scale).toBeLessThan(1);
    expect(fanCard(2, 2).scale).toBeLessThan(fanCard(1, 2).scale);
    expect(fanCard(3, 2).opacity).toBe(0);
    expect(fanCard(-1, 2).x).toBe(-fanCard(1, 2).x);
  });

  it("trades places smoothly half way between two pages", () => {
    expect(fanCard(0.5, 2).scale).toBeCloseTo(fanCard(-0.5, 2).scale);
  });

  it("follows the finger, mirrored in RTL", () => {
    expect(fanDragPages(-78, 1, "ltr")).toBeCloseTo(1);
    expect(fanDragPages(-78, 1, "rtl")).toBeCloseTo(-1);
  });
});

describe("fanCardWidth", () => {
  const tall = (w: number) => w * 1.5;
  it("grows with the screen, within bounds", () => {
    const phone = fanCardWidth(390, 844);
    const laptop = fanCardWidth(1280, 800);
    const desktop = fanCardWidth(1920, 1000);
    expect(phone).toBe(125);
    expect(laptop).toBeGreaterThanOrEqual(phone);
    expect(desktop).toBeGreaterThan(laptop);
    expect(fanCardWidth(3840, 2160)).toBe(168);
  });

  it("leaves both neighbours whole on phones", () => {
    for (const w of [320, 360, 390, 430]) {
      const size = fanCardWidth(w, 800) / 80;
      const { x, scale } = fanCard(1, 4);
      expect((x + 40 * scale) * size).toBeLessThanOrEqual(w / 2);
    }
  });

  it("fits a phone held sideways, between the bar and the buttons", () => {
    expect(tall(fanCardWidth(844, 390))).toBeLessThan(390 - 56 - 64 - 20);
  });
});

describe("glideStep", () => {
  it("closes in on the target and lands on it", () => {
    let at = 3;
    for (let i = 0; i < 40; i += 1) {
      const next = glideStep(at, 4, 16);
      expect(next).toBeGreaterThanOrEqual(at);
      at = next;
    }
    expect(at).toBe(4);
  });

  it("starts a long jump near its end", () => {
    expect(glideStep(0, 200, 16)).toBeGreaterThan(190);
    expect(glideStep(200, 0, 16)).toBeLessThan(10);
  });
});
