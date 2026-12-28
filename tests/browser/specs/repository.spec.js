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

// The names of the boxes below the programs, from the left, and of the rows.
const names = (page, selector) => page.locator(selector).evaluateAll((all) => all.map((own) => {
  // The numbers of the core: a browser can give parts of a pixel.
  const [x, y] = own.getAttribute('transform').match(/[\d.]+/g).map(Number);
  return { name: own.dataset.part, x, y };
}).sort((a, b) => a.y - b.y || a.x - b.x).map((own) => own.name));

test('the places are the same in each view, and a changed library comes in without moving the others', async ({ page }) => {
  const watched = await watch(page, pages().fleet);
  await open(page, pages().fleet, '');
  const stores = await names(page, '#map .box.store');
  const rows = await names(page, '#map .box.small:not(.quiet-box)');
  await expect(box(page, FOLDER)).toContainText('7 programs');
  await expect(box(page, FOLDER)).not.toContainText('libraries');
  await expect(page.locator('#map .frames .line-word')).toHaveText(['17 libraries']);
  for (const hash of ['view=change', 'view=impact&sel=crate:fleet-types']) {
    await goTo(page, hash);
    expect(await names(page, '#map .box.store'), hash).toEqual(stores);
  }
  await goTo(page, 'view=change');
  const changed = await names(page, '#map .box.small:not(.quiet-box)');
  const only = changed.filter((name) => !rows.includes(name));
  expect(only).toEqual(['crate:fleet-routing']);
  await expect(box(page, only[0])).toHaveClass(/m-changed/);
  await expect(box(page, only[0]).locator('.item-text')).toHaveText('3 use it');
  await expect(box(page, only[0]).locator('.item-text')).toBeVisible();
  expect(changed.filter((name) => rows.includes(name))).toEqual(rows.filter((name) => changed.includes(name)));
  expect(await watched.all()).toEqual([]);
});

test('Change shows one line for each program, and its single lines with a selection', async ({ page }) => {
  await open(page, pages().fleet, 'view=change');
  const line = (from, more) => page.locator(`#map .line[data-from="crate:${from}"]${more}`).filter({ visible: true });
  await expect(line('fleet-simulator', '')).toHaveCount(1);
  await expect(line('fleet-simulator', `.m-new[data-to="${FOLDER}"]`)).toHaveCount(1);
  await expect(line('fleet-legacy-import', '')).toHaveCount(1);
  await expect(line('fleet-legacy-import', `.m-removed[data-to="${FOLDER}"]`)).toHaveCount(1);
  await expect(word(page, 'crate:fleet-simulator', FOLDER)).toHaveText('asks 6 of 17');
  await expect(word(page, 'crate:fleet-legacy-import', FOLDER)).toHaveText('asked 2');
  // A folder that holds a change has the mark and the border, not the fill.
  const fill = (name) => box(page, name).locator('.shape').evaluate((shape) => getComputedStyle(shape).fill);
  const [frame, changed] = [await fill(FOLDER), await fill('crate:fleet-routing')];
  expect(frame).not.toBe(changed);
  // Three of its six libraries have a row; the card names the others too.
  await goTo(page, 'view=change&sel=crate:fleet-simulator');
  await expect(line('fleet-simulator', '.m-new')).toHaveCount(4);
});

const SERVICES = 'services outside';

test('many services are rows in one frame, with who asks each one, and one line from each App', async ({ page }) => {
  const watched = await watch(page, pages().market);
  await open(page, pages().market, '');
  await expect(page.locator('#map .frames .line-word')).toHaveText(['Services outside · 6']);
  await expect(page.locator('#map .item .kind')).toHaveCount(6);
  await expect(box(page, 'service:stripe')).toContainText('3 use it');
  await expect(box(page, 'service:openai')).toContainText('jobs, shop');
  await expect(box(page, 'service:twilio')).toContainText('jobs');
  const shop = page.locator('#map .line[data-from="js-app:apps/shop"]').filter({ visible: true });
  await expect(word(page, 'js-app:apps/shop', SERVICES)).toHaveText('calls 3 of 6');
  // The database keeps its box and its line.
  await expect(shop).toHaveCount(3);
  await expect(box(page, 'database:postgresql')).toHaveClass(/store/);
  // A selected App shows each of its own lines, and the card names no frame.
  await selectBox(page, 'js-app:apps/shop');
  await expect(shop.and(page.locator('[data-to="service:stripe"]'))).toHaveCount(1);
  await expect(page.locator('.card .uses .neighbour-part')).toHaveCount(9);
  await goTo(page, 'view=impact&sel=service:stripe');
  await expect(box(page, 'js-app:apps/shop')).toHaveClass(/i-usedby direct/);
  await expect(box(page, 'service:openai')).toHaveClass(/dim/);
  expect(await watched.all()).toEqual([]);
});

test('only an App whose calls are new has a new line to the services', async ({ page }) => {
  await open(page, pages().market, 'view=change');
  const lines = page.locator(`#map .line.marked[data-to="${SERVICES}"]`);
  await expect(lines).toHaveCount(1);
  await expect(lines).toHaveAttribute('data-from', 'js-app:apps/old');
  await expect(word(page, 'js-app:packages/money', SERVICES)).toHaveText('calls 2 of 6, 1 changed');
  await expect(word(page, 'js-app:apps/old', SERVICES)).toHaveText('called 2');
  await expect(box(page, 'service:algolia')).toHaveClass(/m-new/);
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

test('in a narrow window the list of the parts is closed until a click on Parts', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, pages().shop);
  const [button, list] = [page.locator('#parts'), page.locator('#aside')];
  await expect(list).toBeHidden();
  await expect(button).toHaveAttribute('aria-pressed', 'false');
  await button.click();
  await expect(list).toBeVisible();
  await page.reload();
  await expect(list).toBeVisible();
});
