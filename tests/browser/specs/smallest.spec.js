// The smallest app of each language opens: a person tries the tool first with
// an app of one file. In a Rust app with one file and a route, the page had
// no picture to open, and it stayed empty.

const { test, expect } = require('@playwright/test');
const { pages, open } = require('../support/page');
const { APPS } = require('../support/smallest');

const all = [...Object.keys(APPS).map((name) => `smallest-${name}`), 'smallestLocal'];

test('the smallest app of each language opens in each view, and each box has its card', async ({ page }) => {
  test.setTimeout(240_000);
  const errors = [];
  page.on('pageerror', (error) => errors.push(error.message));
  for (const name of all) {
    for (const view of ['structure', 'change', 'impact']) {
      await open(page, pages()[name], `view=${view}`);
      const parts = await page.locator('#map .box:not(.path-box)').evaluateAll((boxes) => boxes.map((box) => box.dataset.part));
      expect(parts.length, `${name}, ${view}`).toBeGreaterThan(0);
      for (const part of new Set(parts)) {
        await open(page, pages()[name], `view=${view}&sel=${part}`);
        await expect(page.locator('.card h2'), `${name}, ${view}, ${part}`).toBeVisible();
      }
    }
    expect(errors, name).toEqual([]);
  }
});

// A quiet row of the list (`README.md`) has a class of its own: with the same
// class as a bare map (12b), it took the box of the open App away.
test('the box of the open App stays after a change of the view', async ({ page }) => {
  let quiet = 0;
  for (const name of Object.keys(APPS)) {
    await open(page, pages()[`smallest-${name}`]);
    const box = page.locator('#map .path-box').first();
    if (await box.count() === 0) continue;
    quiet += await page.locator('#aside .row.bare').count();
    for (const view of ['impact', 'structure']) {
      await page.locator(`[data-view=${view}]`).click();
      await expect(box, `${name}, ${view}`).toBeVisible();
    }
  }
  // Else the test sees nothing.
  expect(quiet).toBeGreaterThan(0);
});

test('the first picture of the smallest app follows its request', async ({ page }) => {
  for (const [name, { sees = [] }] of Object.entries(APPS)) {
    if (sees.length === 0) continue;
    await open(page, pages()[`smallest-${name}`]);
    const text = await page.locator('#map').textContent();
    for (const word of sees) expect(text, name).toContain(word);
    // The head of the frame is never cut.
    const cut = await page.locator('#map .frame-head .text').evaluateAll((heads) => heads.filter((head) => head.scrollWidth > head.clientWidth + 1).map((head) => head.textContent));
    expect(cut, name).toEqual([]);
  }
});

test('the box of the only file is the App: its card, its mark and its impact', async ({ page }) => {
  const box = page.locator('#map .box:not(.path-box)[data-part="crate:tiny"]');
  await open(page, pages()['smallest-rust-table'], 'view=change');
  await expect(box).toHaveClass(/\bchanged\b/);
  await box.click();
  await expect(page.locator('.card h2')).toHaveText('tiny');
  await expect(page.locator('.card .entry', { hasText: 'GET /new' })).toContainText('new');
  await open(page, pages()['smallest-rust-table'], 'view=impact&sel=database:postgresql');
  await expect(page.locator('.impact-line')).toContainText('1 part that uses it may break');
});

test.describe('a shared map', () => {
  test.use({ offline: false });
  test('the smallest Rust app opens in a shared map', async ({ page }) => {
    const { origin, shares } = JSON.parse(process.env.PAGE_TESTS_SERVICE);
    const errors = [];
    page.on('pageerror', (error) => errors.push(error.message));
    await page.goto(`${origin}/s/${shares.smallest.id}#k=${shares.smallest.key}`);
    await expect(page.locator('#map .box:not(.path-box)[data-part="crate:tiny"]')).toContainText('main.rs');
    expect(errors).toEqual([]);
  });
});
