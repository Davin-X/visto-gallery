import { expect, test } from "@playwright/test";

// Regular albums can be reordered: a drag handle on each card plus Move
// earlier / Move later buttons in the card's hover action row. The order is
// persisted to the catalog, so a reload keeps it.
test("Move earlier / Move later buttons reorder album cards", async ({ page }) => {
  await page.setViewportSize({ width: 1500, height: 900 });
  await page.goto("/harness.html?benchmark=40&albums=6", { waitUntil: "domcontentloaded" });
  await page.waitForSelector(".gallery-tile");
  await page.getByRole("button", { name: "Albums", exact: true }).click();

  const names = () => page.locator(".albums-grid .album-meta-name").allTextContents();

  expect((await names()).slice(0, 3)).toEqual([
    "Benchmark Album 0",
    "Benchmark Album 1",
    "Benchmark Album 2",
  ]);

  const cards = page.locator(".albums-grid .album-card-wrap");
  const openMenu = (i: number) =>
    cards
      .nth(i)
      .getByRole("button", { name: /More actions for/ })
      .click();
  const item = (name: string) => page.getByRole("menuitem", { name });

  await openMenu(0);
  await item("Move later").click();
  expect((await names()).slice(0, 3)).toEqual([
    "Benchmark Album 1",
    "Benchmark Album 0",
    "Benchmark Album 2",
  ]);

  await openMenu(1);
  await item("Move earlier").click();
  expect((await names()).slice(0, 3)).toEqual([
    "Benchmark Album 0",
    "Benchmark Album 1",
    "Benchmark Album 2",
  ]);

  // Edge cards cannot move further in the direction they are already on.
  await openMenu(0);
  await expect(item("Move earlier")).toBeDisabled();
  await page.keyboard.press("Escape");
  await openMenu(5);
  await expect(item("Move later")).toBeDisabled();
});

test("dragging an album card by its handle reorders the grid", async ({ page }) => {
  await page.setViewportSize({ width: 1500, height: 900 });
  await page.goto("/harness.html?benchmark=40&albums=6", { waitUntil: "domcontentloaded" });
  await page.waitForSelector(".gallery-tile");
  await page.getByRole("button", { name: "Albums", exact: true }).click();

  const cards = page.locator(".albums-grid .album-card-wrap");
  const movedName = await cards.nth(0).locator(".album-meta-name").textContent();
  const handle = cards.nth(0).locator(".album-card-reorder");

  await cards.nth(0).hover();
  const handleBox = await handle.boundingBox();
  const targetBox = await cards.nth(3).boundingBox();
  // Land on the left edge of the fourth card: "before it", whatever the
  // card width happens to be.
  await page.mouse.move(handleBox!.x + handleBox!.width / 2, handleBox!.y + handleBox!.height / 2);
  await page.mouse.down();
  await page.mouse.move(targetBox!.x + 24, targetBox!.y + targetBox!.height / 2, {
    steps: 6,
  });
  await page.mouse.up();

  // The dropped card is inserted before the fourth card, not after it.
  await expect(cards.nth(2)).toContainText(movedName ?? "");
  expect(await page.locator(".albums-grid .album-meta-name").allTextContents()).toEqual([
    "Benchmark Album 1",
    "Benchmark Album 2",
    "Benchmark Album 0",
    "Benchmark Album 3",
    "Benchmark Album 4",
    "Benchmark Album 5",
  ]);
});
