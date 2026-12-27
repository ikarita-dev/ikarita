// The folder map (20a, 20b; D250 to D256): the folder box on the first
// picture, its picture, its card, its row in the tree and its marks.

const { test, expect } = require('../support/test');
const { pages, watch, open, shown, selectBox } = require('../support/page');

const CRATES = 'dir:crates';
const folderBox = (page) => page.locator(`#map .box[data-part="${CRATES}"]`);

test('the first picture shows the folder crates/ closed, and its button opens it', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  const box = folderBox(page);
  await expect(box).toHaveClass(/folder/);
  await expect(box.locator('.kind')).toHaveText('folder');
  await expect(box.locator('.role-sign')).toHaveCount(1);
  await expect(box.locator('.label')).toHaveText('crates/');
  await expect(box.locator('.summary')).toHaveText('shop-admin, shop-api, shop-cli, shop-core, shop-notify, shop-store');
  await expect(box.locator('.inside')).toHaveText('6 inside›');
  await expect(box).toHaveAttribute('aria-label', 'folder crates/, 6 inside');
  await expect(box.locator(':scope > title')).toHaveText('folder crates/');
  await expect(box.locator('.shape-extra')).toHaveCount(1);
  await box.locator('.inside').click();
  expect(await shown(page)).toMatchObject({ open: CRATES, sel: null, hash: `open=${CRATES}` });
  await expect(page.locator('#live')).toHaveText('folder crates/, 6 parts inside');
  await expect(page.locator('#path .crumb')).toHaveText(['repository repo', 'folder crates/']);
  await expect(page.locator('#map .box[data-part="crate:shop-api"]')).toHaveCount(1);
  expect(await watched.all()).toEqual([]);
});

test('the card of a folder has Inside, the entry points, the code and the neighbours', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  await selectBox(page, CRATES);
  const card = page.locator('.card');
  await expect(card).toHaveAttribute('aria-label', 'Card of crates/');
  await expect(card.locator('.card-kind')).toHaveText('folder');
  const headings = await card.locator('.card-heading').evaluateAll((nodes) => nodes.map((node) => node.firstChild.textContent));
  expect(headings).toEqual(['Inside', 'Entry points and pages', 'Code', 'Uses', 'Used by']);
  await expect(card.locator('.inside-items .part-link')).toHaveCount(6);
  await expect(card.locator('.inside-relations')).toHaveText(/^\d+ relations between the parts inside\.$/);
  await expect(card.locator('.stable-name')).toHaveText(`Name: ${CRATES}`);
  await expect(card.locator('.uses .neighbour-part')).toHaveText(['D1 database shop-production', 'R2 bucket shop-files']);
  // A click on an item shows it on the picture of the folder.
  await card.locator('.inside-items .part-link').filter({ hasText: 'shop-core' }).click();
  expect(await shown(page)).toMatchObject({ open: CRATES, sel: 'crate:shop-core' });
  // The card of the open folder: its path box.
  await page.locator('#map .path-box.open-part').click();
  expect(await shown(page)).toMatchObject({ open: CRATES, sel: CRATES });
  await card.getByRole('button', { name: 'Close' }).click();
  expect(await watched.all()).toEqual([]);
});

test('the row of a folder box in the tree shows the folder, and a double click opens it', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  const row = page.locator(`#aside .row[data-key="${CRATES}"]`);
  await row.locator('.name').click();
  expect(await shown(page)).toMatchObject({ open: null, sel: CRATES });
  await expect(row).toHaveClass(/selected/);
  await row.locator('.name').dblclick();
  expect(await shown(page)).toMatchObject({ open: CRATES, sel: null });
  await expect(row).toHaveClass(/open/);
  // Its chevron still closes and opens the row.
  await row.locator('.chev').click();
  await expect(row).toHaveAttribute('aria-expanded', 'false');
  expect(await watched.all()).toEqual([]);
});

test('in the change view a folder box says what changed inside it', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, 'view=change');
  const box = folderBox(page);
  await expect(box).toHaveClass(/m-changed/);
  await expect(box.locator('.mark-word')).toHaveText('~ changed inside');
  await expect(box.locator('.summary .m-new')).toHaveText('+1 new');
  await expect(box.locator('.summary .m-changed')).toHaveText('~3 changed');
  await expect(box.locator('.summary .m-removed')).toHaveText('−1 removed');
  // The change view counts the removed crate too, as on each box (12b).
  await expect(box).toHaveAttribute('aria-label', 'folder crates/, 7 inside, ~ changed inside');
  // The impact view: the folder is a box of the walk.
  await page.click('#views [data-view="impact"]');
  await selectBox(page, CRATES);
  await expect(page.locator('#map .box[data-part="d1:shop-production"]')).toHaveClass(/i-uses/);
  await expect(page.locator('#note')).toContainText('crates/');
  expect(await watched.all()).toEqual([]);
});

test('the legend names the frame, the line contains, a folder and an outside part, as the picture has them (20b)', async ({ page }) => {
  const file = pages().shop;
  await open(page, file, '');
  const words = () => page.locator('#legend .words').allTextContents();
  await page.click('#facts .legend-button');
  const first = await words();
  expect(first.slice(0, 3)).toEqual([
    'The frame holds the parts of this picture. The boxes above it are the path: each one contains the next.',
    'contains',
    'A folder of the repository. N inside › opens it.',
  ]);
  expect(first).not.toContain('A related part outside this picture.');
  await page.click('#facts .legend-button');
  await open(page, file, 'open=crate:shop-api');
  await page.click('#facts .legend-button');
  expect((await words()).slice(0, 3)).toEqual([
    'The frame holds the parts of this picture. The boxes above it are the path: each one contains the next.',
    'contains',
    'A related part outside this picture.',
  ]);
});

test('in the change view the last path box has the sign of the mark of the open part, and the frame its colour (20b)', async ({ page }) => {
  await open(page, pages().shop, 'view=change&open=dir:crates');
  const last = page.locator('#map .path-box.open-part');
  await expect(last).toHaveClass(/m-changed/);
  await expect(last.locator('.mark-word')).toHaveText('~');
  await expect(page.locator('#map .frame')).toHaveClass(/m-changed/);
  await page.click('#views [data-view="structure"]');
  await expect(page.locator('#map .frame')).not.toHaveClass(/marked/);
});

// The structure view and the impact view draw the places of now (D271):
// no room for the removed row between the frame and the outside row under
// it. The change view keeps that room, with the removed crate in it.
test('the outside row is as far under the frame as the path row is above it, except in the change view', async ({ page }) => {
  const watched = await watch(page, pages().shop);
  const measure = () => page.evaluate(() => {
    const y = (node) => Number(/translate\(\S+ (\S+)\)/.exec(node.getAttribute('transform'))[1]);
    const frame = document.querySelector('#map .frame');
    const path = document.querySelector('#map .path-box');
    const store = document.querySelector('#map .box[data-part="d1:shop-production"]');
    const removed = document.querySelector('#map .box[data-part="crate:shop-legacy-export"]');
    const top = Number(frame.getAttribute('y'));
    return {
      above: top - (y(path) + 34),
      below: y(store) - (top + Number(frame.getAttribute('height'))),
      removed: removed ? y(removed) : null,
      store: y(store),
    };
  });
  for (const view of ['structure', 'impact']) {
    await open(page, pages().shop, `view=${view}&open=dir:crates`);
    const places = await measure();
    expect(places.removed).toBeNull();
    expect(Math.abs(places.below - places.above)).toBeLessThan(0.2);
  }
  await open(page, pages().shop, 'view=change&open=dir:crates');
  const change = await measure();
  expect(change.removed).not.toBeNull();
  expect(change.store).toBeGreaterThan(change.removed);
  expect(Math.abs(change.below - change.above)).toBeLessThan(0.2);
  expect(await watched.all()).toEqual([]);
});
