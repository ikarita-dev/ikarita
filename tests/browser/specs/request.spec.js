// The picture of a request (33a): each top folder has a box (D759), the
// quiet boxes and the rows of the list say the same, the lines that show
// only with their box, and the field of the routes.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, shown } = require('../support/page');

const row = (page, key) => page.locator(`#aside .row[data-key="${key}"]`);
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

// The folders at the top of the list, each with its reason.
const tops = (page) => page.locator('#aside .row[aria-level="2"]:not(.file)').evaluateAll((rows) => rows
  .filter((item) => item.querySelector('.name').textContent.endsWith('/'))
  .map((item) => ({ key: item.dataset.key, name: item.querySelector('.name').textContent, why: item.classList.contains('bare') ? (item.querySelector('.why') || { textContent: '' }).textContent : '' })));

for (const name of ['library', 'orders', 'shelf', 'garden']) {
  test(`${name}: each folder at the top has a box in the first picture, with the reason of its row`, async ({ page }) => {
    const file = pages()[name];
    const watched = await watch(page, file);
    await open(page, file);
    const boxes = await page.locator('#map .box').evaluateAll((all) => all.map((item) => ({ part: item.dataset.part, text: item.textContent })));
    const folders = await tops(page);
    expect(folders.length).toBeGreaterThan(1);
    for (const { key, name: folder, why } of folders) {
      const first = `${folder.split('/')[0]}/`;
      expect(boxes.some(({ part, text }) => part === key || ((text.includes(folder) || text.includes(first)) && text.includes(why))), `${folder} ${why}`).toBe(true);
    }
    await expect(page.locator('#map')).not.toContainText('drawn');
    expect(await watched.all()).toEqual([]);
  });
}

test('a click on a quiet box does the same as a click on its row: the card has the reason and the files', async ({ page }) => {
  const file = pages().library;
  await open(page, file);
  const before = await page.locator('#facts').textContent();
  await box(page, 'dir:tests').click();
  const first = await page.locator('.card').textContent();
  expect(first).toContain('Test code.');
  expect(first).toContain('bootstrap.php');
  await expect(row(page, 'dir:tests')).toHaveClass(/selected/);
  const position = await shown(page);
  await page.keyboard.press('Escape');
  await expect(page.locator('.card')).toBeHidden();
  await row(page, 'dir:tests').locator('.name').click();
  expect(await shown(page)).toMatchObject({ sel: position.sel, open: position.open });
  expect(await page.locator('.card').textContent()).toBe(first);
  // A quiet box is no part of the map: the counts stay.
  expect(await page.locator('#facts').textContent()).toBe(before);
});

test('a click on `+N more` opens the folder', async ({ page }) => {
  await open(page, pages().crowded);
  await page.locator('#map .more-row').first().click();
  expect((await shown(page)).open).toBe('config-folder:config');
});

test('the line of a small box shows only with it', async ({ page }) => {
  await open(page, pages().orders);
  const quiet = page.locator('#map .quiet-line');
  expect(await quiet.count()).toBeGreaterThan(0);
  expect(await quiet.evaluateAll((lines) => lines.every((line) => getComputedStyle(line).display === 'none'))).toBe(true);
  await box(page, 'template-folder:resources/views/orders').click();
  expect(await quiet.evaluateAll((lines) => lines.some((line) => getComputedStyle(line).display !== 'none'))).toBe(true);
});

test('the field of the routes takes an address, a path or a part of one, and a route follows the address', async ({ page }) => {
  await open(page, pages().orders);
  await box(page, 'route-file:routes').click();
  const field = page.locator('.route-field');
  const paths = () => page.locator('.route > span:first-child').allTextContents();
  expect(await paths()).toHaveLength(2);
  for (const [text, count] of [['https://shop.example/orders/7?x=1#top', 1], ['/orders/7/refund/', 1], ['refund', 1], ['ORDERS', 2], ['/none', 0], ['', 2]]) {
    await field.fill(text);
    expect(await paths(), text).toHaveLength(count);
    await expect(page.locator('.routes .count-chip')).toHaveText(String(count));
  }
  await field.fill('/orders/7');
  await page.locator('.route').click();
  await expect(page.locator('.card h2')).toHaveText('GET /orders/{order}');
});

test('one App in a subfolder: the page opens the App, and the picture above it has the other top folders', async ({ page }) => {
  await open(page, pages().nested);
  await expect(page.locator('#map .request')).toHaveCount(1);
  await page.locator('#map .path-box.crumb').first().click();
  await expect(box(page, 'php-app:site')).toBeVisible();
  await expect(box(page, 'dir:docs')).toContainText('documents');
  await expect(box(page, 'dir:infra')).toContainText('settings');
});

test('a window of 1024 px shows the bar and the controls of the size with no cut', async ({ page }) => {
  await page.setViewportSize({ width: 1024, height: 768 });
  await open(page, pages().library);
  const beyond = await page.evaluate(() => [...document.querySelectorAll('button')]
    .filter((item) => item.getClientRects().length && !item.closest('#map') && item.getBoundingClientRect().right > innerWidth).map((item) => item.textContent));
  expect(beyond).toEqual([]);
  expect(await page.evaluate(() => document.documentElement.scrollWidth)).toBe(1024);
});

test('a Rails app: the words show completely, and Impact has the addresses to check', async ({ page }) => {
  const watched = await watch(page, pages().bikes);
  await open(page, pages().bikes);
  const cut = await page.locator('#map .item-text, #map .station .kind, #map .fact-line, #map .path-box .label').evaluateAll((all) => all
    .filter((item) => item.scrollWidth > item.clientWidth + 1).map((item) => item.textContent));
  expect(cut).toEqual([]);
  await box(page, 'ruby-folder:app/models').click({ position: { x: 30, y: 12 } });
  await page.locator('#views [data-view="impact"]').click();
  await expect(page.locator('.card .to-check .route').first()).toBeVisible();
  await expect(page.locator('.card')).not.toContainText('does not know the addresses');
  expect(await watched.all()).toEqual([]);
});
