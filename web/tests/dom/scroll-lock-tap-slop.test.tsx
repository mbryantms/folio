// @vitest-environment jsdom
import { render, screen } from "@testing-library/react";
import { Dialog as DialogPrimitive } from "radix-ui";
import { expect, it } from "vitest";

/**
 * Guards the pnpm patch on react-remove-scroll (patches/, documented in
 * pnpm-workspace.yaml). Every Radix dialog, sheet, menu and select locks
 * scrolling through it, and unpatched it cancels any touchmove on content
 * that cannot scroll, even a 1px drift. On the iPhone Duo's unfolded
 * screen a still finger reports such moves, and WebKit then drops the
 * tap's click, so menu items ignored taps. If this fails after a Renovate
 * bump, the patch no longer applies: re-create it for the new version.
 */
function touch(type: string, target: Element, x: number, y: number) {
  const event = new Event(type, { bubbles: true, cancelable: true });
  const point = [{ clientX: x, clientY: y, target }];
  Object.defineProperty(event, "touches", { value: point });
  Object.defineProperty(event, "changedTouches", { value: point });
  target.dispatchEvent(event);
  return event;
}

it("lets a tap's small drift through and still blocks a drag", () => {
  render(
    <DialogPrimitive.Root open>
      <DialogPrimitive.Portal>
        {/* Radix mounts the dialog's scroll lock on the overlay. */}
        <DialogPrimitive.Overlay />
        <DialogPrimitive.Content aria-describedby={undefined}>
          <DialogPrimitive.Title>Menu</DialogPrimitive.Title>
          <button type="button">Settings</button>
        </DialogPrimitive.Content>
      </DialogPrimitive.Portal>
    </DialogPrimitive.Root>,
  );
  const item = screen.getByRole("button", { name: "Settings" });
  // jsdom anchors the selection on the focused button, and the lock lets
  // moves over a selection through (iOS drag-select); a tap has none.
  window.getSelection()?.removeAllRanges();

  touch("touchstart", item, 100, 200);
  expect(touch("touchmove", item, 102, 203).defaultPrevented).toBe(false);
  expect(touch("touchmove", item, 108, 196).defaultPrevented).toBe(false);
  // Past the 10px slop the gesture is a drag on content that cannot
  // scroll: the lock cancels it, and keeps cancelling for this touch.
  expect(touch("touchmove", item, 100, 230).defaultPrevented).toBe(true);
  expect(touch("touchmove", item, 101, 201).defaultPrevented).toBe(true);

  // A new touch starts as a tap again.
  touch("touchstart", item, 50, 50);
  expect(touch("touchmove", item, 53, 52).defaultPrevented).toBe(false);
});
