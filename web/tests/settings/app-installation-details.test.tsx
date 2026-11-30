// @vitest-environment jsdom
import { act, fireEvent, render, screen } from "@testing-library/react";
import { expect, it, vi } from "vitest";

vi.mock("sonner", () => ({
  toast: { success: vi.fn(), message: vi.fn(), error: vi.fn() },
}));
import { AppInstallation } from "@/components/settings/AppInstallation";

it("shows this device's display details and copies them", async () => {
  const writeText = vi.fn().mockResolvedValue(undefined);
  Object.defineProperty(navigator, "clipboard", {
    configurable: true,
    value: { writeText },
  });
  document.documentElement.style.setProperty("--safe-top", "12px");
  render(<AppInstallation />);
  await act(async () => {
    fireEvent.click(
      screen.getByRole("button", { name: "Copy display details" }),
    );
  });
  expect(writeText).toHaveBeenCalledOnce();
  const details = JSON.parse(writeText.mock.calls[0]![0] as string);
  expect(details.inner).toEqual([window.innerWidth, window.innerHeight]);
  expect(details.pinnedSafeTop).toBe("12px");
  expect(details.envInsets).toHaveLength(4);
  expect(details.safeVars).toHaveLength(4);
  expect(details.viewportUnits).toHaveLength(3);
  expect(details.rail).toBeNull();
  expect(details.scrolling.bodyLocked).toBe(false);
  // Shown on the page too, for when the clipboard is unavailable.
  expect(screen.getByText(/"pinnedSafeTop": "12px"/)).toBeTruthy();
  document.documentElement.style.removeProperty("--safe-top");
});
