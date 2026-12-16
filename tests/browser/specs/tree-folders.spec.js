// The folder rows of the tree (12d, "The rows", "Expanded rows", "A click,
// a double click and the keys"; 12c, "The marks in the tree"; D167): the
// tree follows the folders of the repository, the root crate is one row
// with the repository and its modules are under `src/`, a folder row opens
// and closes, and a closed folder shows that a part inside has a mark.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, goTo, shown } = require('../support/page');

const keys = (page) => page.locator('#aside .row').evaluateAll((nodes) => nodes.map((node) => node.dataset.key));
const names = (page) => page.locator('#aside .row .name').evaluateAll((nodes) => nodes.map((node) => node.textContent));
const row = (page, key) => page.locator(`#aside .row[data-key="${key}"]`);
const focused = (page) => page.evaluate(() => document.activeElement.dataset.key);

test('the root crate is one row with the repository, its modules under src/, the crates under crates/', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  expect(await keys(page)).toEqual(['', 'dir:crates', 'crate:card-payments', 'crate:shelf', 'module:shelf::accounts', 'module:shelf::config']);
  expect((await names(page)).slice(1)).toEqual(['crates/', 'card-payments', 'src/', 'accounts', 'config']);
  expect(await page.locator('#aside .row').evaluateAll((nodes) => nodes.map((node) => node.getAttribute('aria-level')))).toEqual(['1', '2', '3', '2', '3', '3']);
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'true');
  await expect(row(page, 'crate:card-payments')).toHaveAttribute('aria-expanded', 'false');
  await expect(row(page, 'crate:shelf')).toHaveAttribute('aria-expanded', 'true');
  await expect(row(page, 'module:shelf::config')).not.toHaveAttribute('aria-expanded', /.*/);
  // A folder row: its own icon, the final `/` in the quiet colour, the
  // role of a row of the tree.
  for (const key of ['dir:crates', 'crate:shelf']) {
    await expect(row(page, key).locator('.folder-icon')).toHaveCount(1);
    await expect(row(page, key).locator('.slash')).toHaveText('/');
    await expect(row(page, key)).toHaveAttribute('role', 'treeitem');
  }
  await expect(row(page, 'dir:crates').locator('.name')).toHaveAttribute('title', 'folder crates/');
  await expect(row(page, 'crate:shelf').locator('.name')).toHaveAttribute('title', 'crate shelf: its code is in src/');
  // A click on src/ shows the root crate, as a click on a crate row.
  await row(page, 'crate:shelf').locator('.name').click();
  expect(await shown(page)).toMatchObject({ open: null, sel: 'crate:shelf', hash: 'sel=crate:shelf' });
  await expect(row(page, 'crate:shelf')).toHaveClass(/selected/);
  // A double click opens it; the row takes the look of the open part.
  await row(page, 'crate:shelf').locator('.name').dblclick();
  expect(await shown(page)).toMatchObject({ open: 'crate:shelf', sel: null, hash: 'open=crate:shelf' });
  await expect(row(page, 'crate:shelf')).toHaveClass(/open/);
  await expect(row(page, 'crate:shelf')).toHaveAttribute('aria-current', 'location');
  // A click on a folder row opens or closes it, and changes no position;
  // a double click does not close it again.
  await row(page, 'dir:crates').locator('.name').click();
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'false');
  await expect(row(page, 'crate:card-payments')).toHaveCount(0);
  expect((await shown(page)).hash).toBe('open=crate:shelf');
  await row(page, 'dir:crates').locator('.name').dblclick();
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'true');
  expect(await watched.all()).toEqual([]);
});

test('a box of a part in a closed folder marks the folder row with the dashed line', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  await row(page, 'dir:crates').locator('.name').click();
  await page.locator('#map .box[data-part="crate:card-payments"]').hover();
  await expect(row(page, 'dir:crates')).toHaveClass(/hint/);
  await page.locator('#map .box[data-part="crate:shelf"]').hover();
  await expect(row(page, 'crate:shelf')).toHaveClass(/lit/);
  await expect(row(page, 'dir:crates')).not.toHaveClass(/hint/);
  expect(await watched.all()).toEqual([]);
});

test('in the change view a removed part is in its folder, and a closed folder shows a change inside', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(row(page, 'dir:crates').locator('.tmark')).toHaveCount(0);
  await goTo(page, 'view=change');
  expect((await keys(page)).slice(0, 4)).toEqual(['', 'dir:crates', 'crate:card-payments', 'crate:mail-links']);
  await expect(row(page, 'crate:mail-links')).toHaveClass(/removed/);
  await expect(row(page, 'dir:crates').locator('.tmark')).toHaveCount(0);
  await row(page, 'dir:crates').locator('.name').click();
  const mark = row(page, 'dir:crates').locator('.tmark');
  await expect(mark).toHaveText('~');
  await expect(mark).toHaveClass(/light/);
  await expect(mark).toHaveAttribute('title', '~ changed inside this folder');
  // The structure view has no mark.
  await goTo(page, '');
  await expect(row(page, 'dir:crates').locator('.tmark')).toHaveCount(0);
  await expect(row(page, 'crate:mail-links')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('in the impact view a closed folder shows that a part inside is used or uses', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, 'view=impact&sel=crate:shelf');
  await expect(row(page, 'crate:card-payments').locator('.tmark')).toHaveText('▼');
  await row(page, 'dir:crates').locator('.name').click();
  const mark = row(page, 'dir:crates').locator('.tmark');
  await expect(mark).toHaveText('▼');
  await expect(mark).toHaveClass(/light/);
  await expect(mark).toHaveAttribute('title', '▼ uses · inside this folder');
  expect(await watched.all()).toEqual([]);
});

test('the keys work on the folder rows: one Tab stop, Left and Right, Enter', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(page.locator('#aside .row[tabindex="0"]')).toHaveCount(1);
  await page.locator('#aside .row[tabindex="0"]').focus();
  await page.keyboard.press('ArrowDown');
  expect(await focused(page)).toBe('dir:crates');
  await page.keyboard.press('ArrowLeft');
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press('ArrowRight');
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('ArrowRight');
  expect(await focused(page)).toBe('crate:card-payments');
  await page.keyboard.press('ArrowLeft');
  expect(await focused(page)).toBe('dir:crates');
  // Enter on a folder row opens or closes it; no position changes.
  await page.keyboard.press('Enter');
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press('Enter');
  await expect(row(page, 'dir:crates')).toHaveAttribute('aria-expanded', 'true');
  expect((await shown(page)).hash).toBe('');
  await expect(page.locator('#aside .row[tabindex="0"]')).toHaveCount(1);
  // Enter on src/ opens the root crate.
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  expect(await focused(page)).toBe('crate:shelf');
  await page.keyboard.press('Enter');
  expect(await shown(page)).toMatchObject({ open: 'crate:shelf', hash: 'open=crate:shelf' });
  expect(await watched.all()).toEqual([]);
});

test('the packages of a Go module follow their folders, with names that do not repeat the folder', async ({ page }) => {
  const file = pages().garden;
  const watched = await watch(page, file);
  await open(page, file, '');
  expect(await keys(page)).toEqual(['', 'dir:cmd', 'go-package:cmd/garden', 'dir:internal', 'go-package:internal/api', 'go-package:internal/store', 'dir:tools', 'go-module:tools/sync', 'go-package:.']);
  expect((await names(page)).slice(1)).toEqual(['cmd/', 'garden', 'internal/', 'api', 'store', 'tools/', 'sync', '.']);
  await expect(row(page, 'go-module:tools/sync').locator('.name')).toHaveAttribute('title', 'Go module tools/sync');
  // A package folder that holds packages is one row that opens.
  await row(page, 'go-package:internal/api').locator('.chev').click();
  await expect(row(page, 'go-package:internal/api/v2').locator('.name')).toHaveText('v2');
  await expect(row(page, 'go-package:internal/api/v2').locator('.name')).toHaveAttribute('title', 'Go package internal/api/v2');
  await row(page, 'go-module:tools/sync').locator('.chev').click();
  await expect(row(page, 'dir:tools/sync/internal/plan').locator('.name')).toHaveText('internal/plan/');
  await expect(row(page, 'go-package:tools/sync')).toHaveAttribute('aria-level', '4');
  // A package of the root Go module shows its level; the row of the
  // repository is the row of that Go module.
  await row(page, 'go-package:cmd/garden').locator('.name').click();
  expect(await shown(page)).toMatchObject({ open: 'go-module:.', sel: 'go-package:cmd/garden' });
  await expect(row(page, '')).toHaveClass(/open/);
  expect(await watched.all()).toEqual([]);
});

test('the row of the selected part scrolls into the aside, and only the aside scrolls', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.setViewportSize({ width: 1440, height: 320 });
  await open(page, file, '');
  await goTo(page, 'sel=d1:shop-production');
  const area = await page.locator('#aside').boundingBox();
  const box = await row(page, 'd1:shop-production').boundingBox();
  expect(box.y).toBeGreaterThanOrEqual(area.y);
  expect(box.y + box.height).toBeLessThanOrEqual(area.y + area.height + 0.5);
  expect(await page.locator('#aside').evaluate((node) => node.scrollTop)).toBeGreaterThan(0);
  expect(await page.evaluate(() => [window.scrollX, window.scrollY])).toEqual([0, 0]);
  expect(await watched.all()).toEqual([]);
});
