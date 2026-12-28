// The addresses to check of a Rust app (33c): the card of a file in the views
// Impact and Change, the folder of the templates, and the numbers on the boxes.

const { test, expect } = require('../support/test');
const { pages, watch, open } = require('../support/page');

const at = (page, position) => open(page, pages().check, position);
const section = (page) => page.locator('.card .to-check');
const addresses = async (page) => (await section(page).locator('.route > span:first-child').allTextContents()).sort();
const count = (page, part) => page.locator(`#map .box[data-part="${part}"] .route-count`);
const TEMPLATES = 'dir:templates';

test('which URLs does a change of this file reach?', async ({ page }) => {
  const watched = await watch(page, pages().check);
  await at(page, 'view=impact&sel=module:library-desk::clock');
  await expect(section(page).locator('.count-chip')).toHaveText('3 of 13 routes');
  expect(await addresses(page)).toEqual(['/books GET', '/loans/late GET', '/members GET']);
  // Two files have the name `pages`, and the path says which one.
  await expect(section(page).locator('.owner-path')).toHaveText(['src/books/pages.rs', 'src/loans/pages.rs']);
  await expect(section(page).locator('.route-hint')).toHaveText('Each of these routes can use this file. "Can" means: the code of the route can reach it. A request does not always do it.');
  await expect(section(page).locator('.not-in-list')).toHaveText('This list can miss an address. The map does not follow a layer, a job, a function that a template calls or a trait of a library.');
  // A route can show more than one template, so the list has no page and no dash.
  await expect(section(page).locator('.route-page')).toHaveCount(0);
  await expect(count(page, 'module:library-desk::clock')).toHaveText('3 of 13 routes');
  expect(await watched.all()).toEqual([]);
});

test('a file of a library crate has the routes of the app that reaches it', async ({ page }) => {
  await at(page, 'view=impact&sel=module:ledger::change');
  await expect(section(page).locator('.count-chip')).toHaveText('2 of 13 routes');
  expect(await addresses(page)).toEqual(['/loans POST', '/loans/{id} DELETE']);
});

test('a library that several apps use counts no page that the map does not follow', async ({ page }) => {
  await open(page, pages().twoShops, 'view=impact&sel=js-app:ui');
  // The fifth page is MDX: nobody knows what it uses.
  await expect(section(page).locator('.count-chip')).toHaveText('4 of 4 routes');
  await expect(section(page).locator('.route')).toHaveText('Every address4 routes');
  await section(page).locator('.route').click();
  expect((await section(page).locator('.route > span:first-child').allTextContents()).sort()).toEqual(['/bikes', '/cart', '/pay', '/staff']);
});

// The repository has a second app with the same root folder.
test('the folder of the templates has its addresses, and each row says how many', async ({ page }) => {
  await at(page, `view=impact&sel=${TEMPLATES}`);
  expect(await addresses(page)).toEqual(['/*', '/books GET', '/books/{id} GET', '/members GET']);
  // No part uses the folder, so the note must not say that nothing uses it.
  await expect(page.locator('.impact-line')).toContainText('4 routes can use a file of templates/.');
  await expect(page.locator('.impact-line')).not.toContainText('Nothing in this picture uses');
  await expect(page.locator('.card')).toContainText(/layout\.html\s*3 routes/);
});

test('a changed template has the mark in its row, also a row that hides at rest', async ({ page }) => {
  await at(page, 'view=change');
  const signs = await page.locator('#map .frame-row:has(.row-sign)').evaluateAll((all) => all.map((row) => row.dataset.path));
  expect(signs).toEqual(['templates/part12/', 'templates/parts/']);
  await at(page, `view=change&sel=${TEMPLATES}`);
  await expect(section(page).locator('.route-hint')).toContainText('Each of these routes can use parts/book_row.html.');
  expect(await addresses(page)).toEqual(['/books GET', '/books/{id} GET']);
  await at(page, 'view=structure');
  await expect(page.locator('#map .row-sign')).toHaveCount(0);
});

for (const [width, height] of [[1440, 900], [1024, 768]]) {
  test(`a number cuts no button and no word \`for\`, at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    for (const view of ['view=change', 'view=impact&sel=module:library-desk::clock']) {
      await at(page, view);
      expect(await page.locator('#map .route-count').count()).toBeGreaterThan(2);
      const cut = await page.locator('#map .box:has(.route-count) :is(.item-text, .kind, .label, button)').evaluateAll((all) => all
        .filter((item) => item.clientWidth > 0 && item.scrollWidth > item.clientWidth + 1).map((item) => item.textContent));
      expect(cut, view).toEqual([]);
    }
  });
}
