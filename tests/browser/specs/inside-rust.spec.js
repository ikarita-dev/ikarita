// The picture of an open folder (33i) in a Rust app: the sides of the folder,
// and each box has a complete card in Structure and in Impact.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, watch, open, goTo } = require('../support/page');

const AUTH = 'module:bike-club::auth';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

for (const view of ['structure', 'change', 'impact']) {
  test(`the folder that many folders use has one row for each of them in ${view}`, async ({ page }) => {
    const watched = await watch(page, pages().club);
    await open(page, pages().club, `view=${view}&open=${AUTH}`);
    await expect(box(page, 'module:bike-club::bikes')).toContainText('3 files use it');
    await expect(page.locator('#map')).toContainText('module auth · 2 URLs · 4 inside');
    expect(await page.evaluate(inPage)).toEqual([]);
    expect(await watched.all()).toEqual([]);
  });
}

// A line can end at a box with no part, for example the own file of a folder.
for (const name of ['club', 'parcel', 'desk', 'board', 'clinic']) {
  test(`each box of each picture of ${name} opens its card in Structure and in Impact`, async ({ page }) => {
    test.setTimeout(120_000);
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
