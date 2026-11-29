"use client";
import { useEffect } from "react";

/** Keyboard clearance is independent of the hardware safe area. Ignore
 * pinch zoom so accessibility magnification does not move sheets. */
export function VisualViewportSync() {
  useEffect(() => {
    const viewport = window.visualViewport;
    if (!viewport) return;
    const restoreHeight = guardVisualViewportHeight(viewport);
    const root = document.documentElement;
    const update = () => {
      if (viewport.scale !== 1) return;
      const height = saneHeight(viewport.height, viewport.scale);
      const inset = Math.min(
        window.innerHeight,
        Math.max(0, window.innerHeight - height - viewport.offsetTop),
      );
      root.style.setProperty("--keyboard-inset", `${inset}px`);
      root.style.setProperty("--visual-height", `${height}px`);
    };
    update();
    viewport.addEventListener("resize", update);
    viewport.addEventListener("scroll", update);
    return () => {
      viewport.removeEventListener("resize", update);
      viewport.removeEventListener("scroll", update);
      restoreHeight();
      root.style.removeProperty("--keyboard-inset");
      root.style.removeProperty("--visual-height");
    };
  }, []);
  return null;
}

/**
 * The iPhone Duo's installed web app reports `visualViewport.height` as
 * -33554432 after the phone is unfolded and folded again (and, in the
 * simulator, after the keyboard closes once), until the app restarts.
 * Every reader of the height then goes wrong: the sheet / rail sizes here
 * (`--visual-height`, `--keyboard-inset`) and the viewport Radix's
 * positioning library (Floating UI) clamps menus and popovers into, which
 * opens them off screen (measured on the Duo by another app hitting the
 * same value, coder/xum#8043).
 *
 * Shadow the prototype getter with one on the instance that answers the
 * layout viewport's height (scaled for pinch zoom) whenever the real value
 * is not a positive number, so every reader sees a usable height. Returns
 * the undo. Does nothing where the getter cannot be found (old engines,
 * jsdom stand-ins); the sync above still passes its own reads through
 * `saneHeight`.
 */
export function guardVisualViewportHeight(
  viewport: VisualViewport,
): () => void {
  const proto = Object.getPrototypeOf(viewport) as object | null;
  const native = proto
    ? Object.getOwnPropertyDescriptor(proto, "height")?.get
    : undefined;
  if (!native || Object.hasOwn(viewport, "height")) return () => {};
  try {
    Object.defineProperty(viewport, "height", {
      configurable: true,
      enumerable: true,
      get(this: VisualViewport) {
        return saneHeight(native.call(this) as number, this.scale);
      },
    });
  } catch {
    return () => {};
  }
  return () => {
    delete (viewport as { height?: number }).height;
  };
}

/** `height` when it is a usable viewport height, else the layout
 *  viewport's height in the visual viewport's units. */
export function saneHeight(height: number, scale: number): number {
  if (Number.isFinite(height) && height > 0) return height;
  const s = Number.isFinite(scale) && scale > 0 ? scale : 1;
  return window.innerHeight / s;
}
