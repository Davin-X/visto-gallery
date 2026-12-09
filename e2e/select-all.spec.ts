import { expect, test } from "@playwright/test";

// Select all must cover every matching item, not just the 250 loaded on the
// first page, and Batch must receive all of them.
test("Select all spans unloaded pages and Batch gets every item", async ({ page }) => {
  await page.goto("/harness.html?benchmark=1200", { waitUntil: "domcontentloaded" });
  const firstTile = page.locator(".gallery-tile").first();
  await firstTile.waitFor({ timeout: 30_000 });

  await firstTile.getByTitle("Add to selection").check();
  await page.getByRole("button", { name: "Select all 1,200" }).click();
  await expect(page.locator(".selection-bar-count")).toContainText("1,200");

  await page.locator(".selection-bar-action", { hasText: "Batch" }).click();
  await expect(page.getByText("1,200", { exact: true }).first()).toBeVisible();
});
