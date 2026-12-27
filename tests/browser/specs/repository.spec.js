// The first picture of a repository with several Apps (33j): the programs,
// the libraries, the tables and the services, and what each view says.

const { test, expect } = require('../support/test');
const { afterFit } = require('../support/checks');
const { pages, watch, open, goTo, shown, selectBox } = require('../support/page');

const FOLDER = 'dir:crates';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const word = (page, from, to) => page.locator(`#map .line-word[data-from="${from}"][data-to="${to}"]`);
const marked = (page) => page.locator('#map .box.direct').evaluateAll((all) => all.map((own) => own.dataset.part).sort());

test('the first picture says what each program answers, and how many Apps use each library', async ({ page }) => {
  const watched = await watch(page, pages().shop);
  await open(page, pages().shop, '');
  await expect(box(page, FOLDER)).toContainText('3 programs · 3 libraries');
  await expect(box(page, 'crate:shop-api')).toContainText('4 URLs · /orders, /products');
  await expect(box(page, 'crate:shop-cli')).toContainText('2 commands · export, import');
  await expect(box(page, 'crate:shop-core').locator('.item-text')).toHaveText('5 use it');
  await expect(page.locator('#map .frame-head')).toContainText('2 lines between libraries are on the cards');
  // No line shows from one library to another; the card has it.
  const between = page.locator('#map .line:not(.quiet-line)[data-from="crate:shop-store"][data-to="crate:shop-core"]');
  await expect(between).toHaveCount(0);
  await selectBox(page, 'crate:shop-store');
  await expect(page.locator('.card .uses')).toContainText('shop-core');
  // The legend has no frame, no path and no part of another picture.
  await page.click('#facts .legend-button');
  const legend = await page.locator('#legend .words').allTextContents();
  expect(legend[0]).toBe('An exact relation: "A uses B". The arrow is at the part that is used.');
  expect(await watched.all()).toEqual([]);
});

test('Impact goes through no folder, and shows what `+N more` hides', async ({ page }) => {
  const watched = await watch(page, pages().fleet);
  await open(page, pages().fleet, '');
  await expect(box(page, 'crate:fleet-auth')).toHaveCount(0);
  await goTo(page, 'view=impact&sel=crate:fleet-admin');
  await expect(box(page, 'crate:fleet-auth')).toHaveClass(/i-uses direct/);
  // The folder around the marked Apps has no mark of its own.
  await expect(box(page, FOLDER)).not.toHaveClass(/i-uses|i-usedby|dim/);
  // The word of a line that is not on the way is as quiet as the line.
  await expect(word(page, 'crate:fleet-api', FOLDER)).toHaveClass(/dim/);
  await expect(word(page, 'crate:fleet-admin', FOLDER)).not.toHaveClass(/dim/);
  // Only what the program uses itself: not each store that a library has.
  await expect(box(page, 'kv:CACHE')).not.toHaveClass(/ direct/);
  expect(await page.evaluate(afterFit)).toEqual([]);
  await goTo(page, '');
  await expect(page.locator('#map .line-word.dim')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('the card of a folder names what its Apps use outside, and Impact starts at each of them', async ({ page }) => {
  await open(page, pages().shop, `sel=${FOLDER}`);
  await expect(page.locator('.card .uses .neighbour-part')).toHaveText(['D1 database shop-production', 'R2 bucket shop-files']);
  await goTo(page, `view=impact&sel=${FOLDER}`);
  expect(await marked(page)).toEqual(['d1:shop-production', 'r2:shop-files']);
});

test('an old link into the folder opens the same picture as before', async ({ page }) => {
  await open(page, pages().shop, `open=${FOLDER}&sel=crate:shop-api`);
  expect(await shown(page)).toMatchObject({ open: FOLDER, sel: 'crate:shop-api' });
  await expect(page.locator('#note .notice')).toHaveCount(0);
});

test('the picture of the repository has no cut text and no scroll in a narrow window', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  for (const view of ['', 'view=change', 'view=impact&sel=crate:shop-core']) {
    await open(page, pages().shop, view);
    await expect(box(page, 'crate:shop-api')).toBeVisible();
    const cut = await page.locator('#map .item .text').evaluateAll((all) => all.filter((own) => own.scrollHeight > own.clientHeight + 1).length);
    expect(cut, view).toBe(0);
  }
});
