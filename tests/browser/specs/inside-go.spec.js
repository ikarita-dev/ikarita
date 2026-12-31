// The picture of an open Go package (33i): the databases at the right, the
// words of an app whose routes are not read, and a complete card for each box
// in Structure and in Impact.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, watch, open, goTo, snapshot } = require('../support/page');
const { openPhone, ready, rect } = require('../support/phone');

const SERVER = 'go-package:internal/server';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

for (const view of ['structure', 'change', 'impact']) {
  test(`a Go package shows each database that it reaches in ${view}`, async ({ page }) => {
    const watched = await watch(page, pages().plots);
    await open(page, pages().plots, `view=${view}&open=${SERVER}`);
    await expect(box(page, '/internal/store/db/sqlite/sqlite.go')).toContainText('package asks SQLite');
    for (const name of ['mysql', 'postgresql', 'sqlite']) await expect(box(page, `database:${name}`)).toBeVisible();
    await expect(page.locator('#map')).toContainText('Go package internal/server · 3 URLs, some can be missing · 4 inside');
    await expect(page.locator('#map')).toContainText('9 of 12 used here');
    expect(await page.evaluate(inPage)).toEqual([]);
    expect(await watched.all()).toEqual([]);
  });
}

test('a Go package with a router type of the app says that its URLs are not read', async ({ page }) => {
  await open(page, pages().plots, 'open=go-package:internal/admin');
  await expect(page.locator('#map')).toContainText('Go package internal/admin · URLs are not read · 3 inside');
  await expect(box(page, '/internal/admin/routes.go')).toContainText('URLs are not read');
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 390, height: 844 }, hasTouch: true, offline: false });
  // Who asks the folder is one swipe to the left (12h, D1186).
  test('an open package starts at the left side of its frame', async ({ page }) => {
    const data = snapshot(pages().plots);
    await openPhone(page, 'plots', { data, hash: `open=${SERVER}` });
    await ready(page);
    const frame = await rect(page, '#map .frame');
    expect(frame.left).toBeGreaterThan(30);
    expect(frame.left).toBeLessThan(50);
    await expect(box(page, '/internal/server/routes.go')).toBeInViewport({ ratio: 0.5 });
  });

  test('the first picture still starts at its first box', async ({ page }) => {
    await openPhone(page, 'plots', { data: snapshot(pages().plots) });
    await ready(page);
    const first = await rect(page, `#map .box.station[data-part="${SERVER}"] .shape`);
    expect(first.left).toBeGreaterThan(0);
    expect(first.left).toBeLessThan(20);
  });
});

// A line can end at a box with no part, for example the packages with no row.
for (const name of ['plots', 'stock']) {
  test(`each box of each picture of ${name} opens its card in Structure and in Impact`, async ({ page }) => {
    test.setTimeout(180_000);
    const errors = [];
    let place = '';
    page.on('pageerror', (error) => errors.push(`${place}: ${error.message}`));
    await open(page, pages()[name], '');
    const levels = await page.evaluate(() => {
      const data = JSON.parse(document.getElementById('ikarita-data').textContent);
      return data.levels.map((level) => level.open).filter(Boolean);
    });
    expect(levels.length).toBeGreaterThan(0);
    for (const level of levels) {
      await goTo(page, `open=${level}`);
      const parts = await page.locator('#map .box[data-part]').evaluateAll((all) => [...new Set(all.map((own) => own.dataset.part))]);
      for (const view of ['', '&view=impact']) for (const part of parts) {
        place = `${level}${view} ${part}`;
        await goTo(page, `open=${level}${view}&sel=${part}`);
      }
    }
    expect(errors).toEqual([]);
  });
}
