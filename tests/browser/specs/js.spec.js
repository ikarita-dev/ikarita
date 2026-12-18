// The maps of the TypeScript and JavaScript reader on the page (19a to
// 19e, ticket 23): a level of 150 boxes that draws fast and stays legible,
// the quiet line of the files that an App leaves out, the languages that
// the map cannot read, the word "serves", and the text of a package.json.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, selectBox } = require('../support/page');
const { LARGE } = require('../support/js');

const PARTS = 'js-folder:src/parts';

test('a folder with 150 code files draws its level fast, with legible boxes', async ({ page, browserName }, info) => {
  const file = pages().jsLarge;
  const watched = await watch(page, file);
  await open(page, file, 'open=js-folder%3Asrc');
  // The time from a click on "N inside" of the large folder to the first
  // frame after it (12g: the median of 5 runs).
  const times = [];
  for (let run = 0; run < 5; run += 1) {
    await open(page, file, 'open=js-folder%3Asrc');
    times.push(await page.evaluate((part) => new Promise((resolve) => {
      const start = performance.now();
      document.querySelector(`#map .box[data-part="${part}"] .inside`).click();
      requestAnimationFrame(() => resolve(performance.now() - start));
    }), PARTS));
  }
  times.sort((a, b) => a - b);
  console.log(`${browserName}: the level of ${LARGE} boxes in ${times.map((t) => t.toFixed(1)).join(', ')} ms`);
  if (browserName === 'chromium') expect(times[2]).toBeLessThan(300);
  await expect(page.locator('#map .box[data-part^="js-file:src/parts/"]')).toHaveCount(LARGE);
  // No two boxes overlap, and at 100% each label is legible: 12 px or
  // more on the screen. At the fit, the level shows whole, smaller.
  const boxes = await page.locator('#map .box[data-part^="js-file:src/parts/"]').evaluateAll((all) => all.map((box) => {
    const rect = box.getBoundingClientRect();
    const label = box.querySelector('.label').getBoundingClientRect();
    return { x: rect.x, y: rect.y, w: rect.width, h: rect.height, label: label.height };
  }));
  const overlaps = boxes.some((a, i) => boxes.some((b, j) => i < j && a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h));
  expect(overlaps).toBe(false);
  for (let step = 0; step < 30 && parseInt(await page.locator('#percent').textContent(), 10) < 100; step += 1) {
    await page.click('#larger');
  }
  const label = await page.locator('#map .box[data-part^="js-file:src/parts/"] .label').first().evaluate((node) => node.getBoundingClientRect().height);
  expect(label).toBeGreaterThanOrEqual(12);
  expect(await watched.all()).toEqual([]);
  // The pictures come last: for a screenshot Playwright adds a style of its
  // own, which WebKit reports as refused by the content policy of the page.
  await page.click('#fit');
  for (const ground of ['ink', 'paper']) {
    if (ground === 'paper') await page.click('#ground [data-ground="paper"]');
    await info.attach(`large-folder-${ground}`, { body: await page.screenshot(), contentType: 'image/png' });
  }
});

test('the card of an App names the files that are not on the map', async ({ page }) => {
  await open(page, pages().jsLeftOut, 'open=');
  await selectBox(page, 'js-app:.');
  await expect(page.locator('.card .left-out')).toHaveText(
    'Not on the map: 3 tests, 1 story, 2 scripts, 1 configuration file, 1 generated file, 2 built files, 1 file of types, 2 minified files, 1 third-party file.',
  );
});

test('the first picture names the languages that the map cannot read', async ({ page }) => {
  await open(page, pages().jsNotRead, 'open=');
  await expect(page.locator('#facts .facts-text')).toContainText('not read: Shell 1 file');
  // Since 0.1.0-alpha.12 the map reads Vue, Svelte and Astro files (D379).
  await open(page, pages().jsComponents, 'open=');
  await expect(page.locator('#facts .facts-text')).not.toContainText('not read');
  await open(page, pages().shop, 'open=');
  await expect(page.locator('#facts .facts-text')).not.toContainText('not read');
});

test('a Worker serves its website, and the card of a package says where its text comes from', async ({ page }) => {
  await open(page, pages().jsServed, 'open=');
  await selectBox(page, 'js-app:web');
  await expect(page.locator('.card .used-by .how')).toHaveText('exact: serves web/dist');
  await open(page, pages().jsOne, 'open=');
  await selectBox(page, 'js-app:.');
  await expect(page.locator('.card .text-from').first()).toHaveText('From package.json');
});
