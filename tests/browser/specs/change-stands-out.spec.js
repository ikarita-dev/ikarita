// The change stands out in the view Change (38a): the boxes with no mark are
// quiet, no box moves, and a quiet box is complete again when a person
// goes to it.

const { test, expect } = require('../support/test');
const { pages, open, goTo, selectBox } = require('../support/page');

const QUIET = 0.6;

// Each box of the map, but not the open folders and the box of the path.
const boxes = (page) => page.locator('#map .box:not(.open-folder, .path-box)').evaluateAll((all) => all.map((box) => ({
  part: box.dataset.part,
  marked: box.classList.contains('marked'),
  strength: Number(getComputedStyle(box).opacity),
  place: box.getAttribute('transform'),
})));
const strengthOf = (page, part) => page.locator(`#map .box[data-part="${part}"]`).evaluate((box) => Number(getComputedStyle(box).opacity));

for (const name of ['fleet', 'library', 'base']) {
  test(`only the boxes with no mark are quiet, and none moves: ${name}`, async ({ page }) => {
    await open(page, pages()[name], '');
    const before = await boxes(page);
    expect(new Set(before.map((box) => box.strength))).toEqual(new Set([1]));
    await goTo(page, 'view=change');
    await expect(page.locator('#map .box.marked').first()).toBeVisible();
    const now = await boxes(page);
    for (const box of now) expect(box.strength, box.part).toBe(box.marked ? 1 : QUIET);
    expect(now.some((box) => !box.marked)).toBe(true);
    for (const frame of await page.locator('#map .open-folder').all()) await expect(frame).toHaveCSS('opacity', '1');
    // The view Impact and the view Structure have their own rules.
    await goTo(page, '');
    expect(await boxes(page)).toEqual(before);
  });
}

test('a quiet box is complete under the pointer, with the focus and when it is selected', async ({ page }) => {
  await open(page, pages().library, 'view=change');
  const { part } = (await boxes(page)).find((box) => !box.marked);
  const box = page.locator(`#map .box[data-part="${part}"]`);
  await page.mouse.move(2, 2);
  expect(await strengthOf(page, part)).toBe(QUIET);
  await box.hover();
  expect(await strengthOf(page, part)).toBe(1);
  await page.mouse.move(2, 2);
  await expect(box).toHaveCSS('opacity', String(QUIET));
  await selectBox(page, part);
  await page.mouse.move(2, 2);
  expect(await strengthOf(page, part)).toBe(1);
  await page.keyboard.press('Escape');
  await page.mouse.move(2, 2);
  // Escape leaves the focus on the box: a person who uses the keyboard reads it.
  await expect(box).toBeFocused();
  expect(await strengthOf(page, part)).toBe(1);
});

test('the note says that it counts boxes, and names the compared point', async ({ page }) => {
  await open(page, pages().fleet, 'view=change');
  const line = page.locator('#note .summary-line');
  await expect(line).toHaveText(/may be affectedBoxes in this picture\. Compared with HEAD~1 \([0-9a-f]{7}\)\.$/);
});

test('with nothing to compare, no box is quiet', async ({ page }) => {
  await open(page, pages().garden, 'view=change');
  await expect(page.locator('#note')).toContainText('Nothing to compare');
  const all = await boxes(page);
  expect(all.length).toBeGreaterThan(1);
  expect(new Set(all.map((box) => box.strength))).toEqual(new Set([1]));
});
