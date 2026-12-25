// The picture of a request in a Rust app (33c): `src/` open with three
// columns, the words `for ...`, the helpers with `+N more`, and what a person
// finds in it.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, shown } = require('../support/page');

const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const names = (page) => page.locator('#map .box').evaluateAll((all) => all.map((item) => item.dataset.part));
const more = (page) => page.locator('#map .more-row');

test('the first picture is the request, and no module stands outside src/', async ({ page }) => {
  const watched = await watch(page, pages().desk);
  await open(page, pages().desk);
  await expect(page.locator('#map .line-word', { hasText: /^request$/ })).toHaveCount(1);
  const all = await page.locator('#map .box').evaluateAll((items) => items.map((item) => {
    const { x, y, right, bottom } = item.getBoundingClientRect();
    return { part: item.dataset.part, frame: item.classList.contains('open-folder'), x, y, right, bottom };
  }));
  const source = all.find((item) => item.frame);
  const outside = all.filter((item) => item.part.startsWith('module:') && (item.x < source.x || item.y < source.y || item.right > source.right || item.bottom > source.bottom));
  expect(outside).toEqual([]);
  expect(await watched.all()).toEqual([]);
});

test('the words of the boxes and of the lines show completely', async ({ page }) => {
  for (const name of ['desk', 'board']) {
    await open(page, pages()[name]);
    const cut = await page.locator('#map .item-text, #map .station .kind, #map .fact-line, #map .path-box .label').evaluateAll((all) => all
      .filter((item) => item.scrollWidth > item.clientWidth + 1).map((item) => item.textContent));
    expect(cut, name).toEqual([]);
  }
});

test('the name of a folder never says that it is a file', async ({ page }) => {
  await open(page, pages().desk);
  const titles = await page.locator('#map .box > title').evaluateAll((all) => all.map((item) => item.textContent.split(': ')[0]));
  const plain = titles.filter((title) => /^(folder|file) /.test(title));
  expect(plain.length).toBeGreaterThan(0);
  expect(plain.filter((title) => title.startsWith('folder ') !== title.endsWith('/'))).toEqual([]);
});

test('data that leaves the app and the static folder show', async ({ page }) => {
  await open(page, pages().board);
  const words = await page.locator('#map .line-word').allTextContents();
  for (const word of ['request', 'shows', 'loads scripts', 'sends e-mails', 'reads']) expect(words).toContain(word);
  await expect(box(page, 'service:smtp')).toContainText('host in the settings');
  await expect(box(page, 'database:sqlite')).toContainText('1 table');
  await expect(page.locator('#map .box', { hasText: 'assets/' })).toContainText('static folder');
});

test('at most 12 rows of helpers; a click on the last one shows the others', async ({ page }) => {
  const watched = await watch(page, pages().desk);
  await open(page, pages().desk);
  const before = await names(page);
  expect(before).not.toContain('module:library-desk::note13');
  const count = Number((await more(page).textContent()).match(/^\+(\d+) more$/)[1]);
  await more(page).click();
  expect(await watched.all()).toEqual([]);
  const after = await names(page);
  expect(after).toContain('module:library-desk::note13');
  expect(after).toHaveLength(before.length + count);
  await expect(more(page)).toHaveCount(0);
});

test('the view Change shows a changed helper', async ({ page }) => {
  await open(page, pages().desk);
  expect(await names(page)).not.toContain('module:library-desk::note12');
  await page.locator('#views [data-view="change"]').click();
  await expect(box(page, 'module:library-desk::note12')).toBeVisible();
});

test('the view Impact shows the selected helper and its direct neighbours', async ({ page }) => {
  await open(page, pages().desk);
  await box(page, 'module:library-desk::clock').click();
  await page.locator('#views [data-view="impact"]').click();
  await expect(box(page, 'module:library-desk::note13')).toBeVisible();
  expect((await shown(page)).sel).toBe('module:library-desk::clock');
  await box(page, 'module:library-desk::note13').click();
  await expect(box(page, 'module:library-desk::note13')).toHaveClass(/selected/);
  // A part with no hidden neighbour has the short list.
  await page.keyboard.press('Escape');
  await expect(more(page)).toHaveCount(1);
});

test('the view Impact draws only the lines of the selected part, and the columns stay faint', async ({ page }) => {
  await open(page, pages().desk);
  await expect(page.locator('#map.many-pairs')).toHaveCount(1);
  await box(page, 'module:library-desk::shelf').click();
  await page.locator('#views [data-view="impact"]').click();
  const lines = await page.locator('#map .line').evaluateAll((all) => all.map((line) => {
    const style = getComputedStyle(line);
    const { from, to } = line.dataset;
    return { shows: style.display !== 'none', faint: Number(style.opacity) < 0.2, own: [from, to].includes('module:library-desk::shelf'), pair: line.classList.contains('quiet-line') };
  }));
  expect(lines.filter((line) => line.own && line.shows && !line.faint).length).toBeGreaterThan(0);
  // The other pairs do not show, and the lines of the columns are faint.
  expect(lines.filter((line) => !line.own && line.pair && line.shows)).toEqual([]);
  expect(lines.filter((line) => !line.own && line.shows && !line.faint)).toEqual([]);
  expect(lines.filter((line) => !line.own && line.shows).length).toBeGreaterThan(0);
});
