/**
 * Jumping to a page in webtoon view, in a real browser: the smooth scroll
 * takes over a second, and the counter used to follow the pages it passed
 * ("Page 29" after choosing 30). jsdom covers the hook's logic
 * (`tests/dom/use-webtoon-page-tracking.test.tsx`); only a browser has the
 * real scroll timing and observer delivery.
 */
import { test, expect } from "@playwright/test";

import { csrfToken, json, registrationOpen } from "./support/admin";

test("webtoon jump stays on the chosen page", async ({
  page,
  context,
  request,
}) => {
  test.skip(
    !(await registrationOpen(request)),
    "needs the Rust origin with COMIC_LOCAL_REGISTRATION_OPEN=true (compose.test.yml)",
  );
  await page.setViewportSize({ width: 900, height: 800 });

  const series = (
    await json<{ items: { id: string; slug: string; name: string }[] }>(
      page.request.get("/api/series?limit=50"),
    )
  ).items.find((s) => s.name === "Long Scroll")!;
  expect(series, "fixture series Long Scroll").toBeTruthy();
  const issue = (
    await json<{ items: { id: string; slug: string }[] }>(
      page.request.get(`/api/series/${series.slug}/issues`),
    )
  ).items[0]!;
  const headers = { "X-CSRF-Token": await csrfToken(context) };
  await json(
    page.request.post("/api/progress", {
      headers,
      data: { issue_id: issue.id, page: 0, finished: false },
    }),
  );
  await json(
    page.request.put(`/api/me/series/${series.id}/reader-prefs`, {
      headers,
      data: { view_mode: "webtoon", fit_mode: "width" },
    }),
  );
  await page.addInitScript(() => {
    window.localStorage.setItem("reader:firstRunSeen:v1", "1");
  });

  await page.goto(`/read/${series.slug}/${issue.slug}`);
  const chrome = page.getByTestId("reader-chrome");
  await expect(chrome).toBeAttached({ timeout: 15_000 });
  const target = page.locator('[data-page-idx="29"]');
  await expect(target).toBeAttached();
  await expect(async () => {
    if ((await chrome.getAttribute("data-state")) !== "open") {
      await page.keyboard.press("t");
    }
    await expect(chrome).toHaveAttribute("data-state", "open");
  }).toPass();

  // Record every value the counter shows from here on.
  await page.evaluate(() => {
    const seen: string[] = [];
    (window as unknown as { __seen: string[] }).__seen = seen;
    const read = () => {
      const label = document
        .querySelector('[aria-label*="click to jump"]')
        ?.getAttribute("aria-label");
      if (label && seen.at(-1) !== label) seen.push(label);
      requestAnimationFrame(read);
    };
    read();
  });

  await page.getByRole("button", { name: /click to jump/ }).click();
  await page.getByRole("spinbutton", { name: /^Jump to page/ }).fill("30");
  await page.keyboard.press("Enter");
  await expect
    .poll(() => target.evaluate((el) => el.getBoundingClientRect().top), {
      message: "page 30 reaches the top of the viewport",
    })
    .toBeCloseTo(0, 0);
  await page.waitForTimeout(500); // late observer callbacks

  expect(
    await page.evaluate(
      () => (window as unknown as { __seen: string[] }).__seen,
    ),
  ).toEqual(["Page 1 / 40; click to jump", "Page 30 / 40; click to jump"]);
  await expect
    .poll(
      async () =>
        (
          await json<{ records: { page: number }[] }>(
            page.request.get(
              `/api/progress?issue_id=${encodeURIComponent(issue.id)}`,
            ),
          )
        ).records[0]?.page,
    )
    .toBe(29);

  // Ordinary scrolling still moves the counter.
  await page.mouse.move(450, 400);
  await page.mouse.wheel(0, 3000);
  await expect
    .poll(() =>
      page.evaluate(() =>
        (window as unknown as { __seen: string[] }).__seen.at(-1),
      ),
    )
    .toBe("Page 32 / 40; click to jump");
});
