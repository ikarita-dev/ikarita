// The list "Parts" in the page (12d, "The rows", "Expanded rows", "A
// click, a double click and the keys"; 12c, "The marks in the tree"; D750
// to D756): the folders and files of the repository, a row with no box
// opens and closes or shows its reason, a closed folder shows that a row
// inside has a mark, and the parts outside the folder.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, goTo, shown } = require('../support/page');

const keys = (page) => page.locator('#aside .row').evaluateAll((nodes) => nodes.map((node) => node.dataset.key));
const names = (page) => page.locator('#aside .row .name').evaluateAll((nodes) => nodes.map((node) => node.textContent));
const row = (page, key) => page.locator(`#aside .row[data-key="${key}"]`);
const focused = (page) => page.evaluate(() => document.activeElement.dataset.key);

test('the root crate is on the row src/, the crates are under crates/, the files of the root folder follow', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  expect(await keys(page)).toEqual(['', 'crate:card-payments', 'crate:shelf', '/Cargo.toml']);
  expect((await names(page)).slice(1)).toEqual(['crates/card-payments/', 'src/', 'Cargo.toml']);
  expect(await page.locator('#aside .row').evaluateAll((nodes) => nodes.map((node) => node.getAttribute('aria-level')))).toEqual(['1', '2', '2', '2']);
  await expect(row(page, 'crate:shelf')).toHaveAttribute('aria-expanded', 'false');
  await expect(row(page, '/Cargo.toml')).not.toHaveAttribute('aria-expanded', /.*/);
  for (const key of ['crate:card-payments', 'crate:shelf']) {
    await expect(row(page, key).locator('.folder-icon')).toHaveCount(1);
    await expect(row(page, key).locator('.slash').last()).toHaveText('/');
    await expect(row(page, key)).toHaveAttribute('role', 'treeitem');
  }
  // The name of a part that is not the name of its folder.
  await expect(row(page, 'crate:shelf').locator('.why')).toHaveText('shelf');
  await expect(row(page, 'crate:shelf').locator('.name')).toHaveAttribute('title', 'src/ · crate shelf');
  // A click on src/ shows the root crate, as a click on a crate row.
  await row(page, 'crate:shelf').locator('.name').click();
  expect(await shown(page)).toMatchObject({ open: null, sel: 'crate:shelf', hash: 'sel=crate:shelf' });
  await expect(row(page, 'crate:shelf')).toHaveClass(/selected/);
  await expect(row(page, 'crate:shelf')).toHaveAttribute('aria-selected', 'true');
  // A double click opens it; the row takes the look of the open part.
  await row(page, 'crate:shelf').locator('.name').dblclick();
  expect(await shown(page)).toMatchObject({ open: 'crate:shelf', sel: null, hash: 'open=crate:shelf' });
  await expect(row(page, 'crate:shelf')).toHaveClass(/open/);
  await expect(row(page, 'crate:shelf')).toHaveAttribute('aria-current', 'location');
  // The chevron opens the row; its modules are on their folder and file.
  await row(page, 'crate:shelf').locator('.chev').click();
  expect((await keys(page)).slice(2, 6)).toEqual(['crate:shelf', 'module:shelf::accounts', 'module:shelf::config', '/src/lib.rs']);
  expect((await shown(page)).hash).toBe('open=crate:shelf');
  expect(await watched.all()).toEqual([]);
});

test('a row with no part is grey and says its reason: a folder selects its quiet box, a file gets the focus', async ({ page }) => {
  const file = pages().library;
  const watched = await watch(page, file);
  await open(page, file, '');
  const before = await shown(page);
  const reason = (key) => row(page, key).locator('.why');
  await expect(reason('dir:tests')).toHaveText('test code');
  await expect(row(page, 'dir:tests')).toHaveClass(/bare/);
  // A click opens the folder and selects its quiet box (D759), another
  // click closes it.
  await row(page, 'dir:tests').locator('.name').click();
  await expect(row(page, 'dir:tests')).toHaveAttribute('aria-expanded', 'true');
  await expect(row(page, '/tests/bootstrap.php')).toHaveCount(1);
  expect(await shown(page)).toMatchObject({ open: before.open, sel: 'dir:tests' });
  await expect(page.locator('#map .box[data-part="dir:tests"]')).toHaveClass(/selected/);
  await expect(reason('/tests/bootstrap.php')).toBeHidden();
  await row(page, '/tests/bootstrap.php').click();
  await expect(reason('/tests/bootstrap.php')).toBeVisible();
  await expect(reason('/tests/bootstrap.php')).toHaveText('test code');
  expect(await focused(page)).toBe('/tests/bootstrap.php');
  await row(page, 'dir:tests').locator('.name').click();
  await expect(row(page, 'dir:tests')).toHaveAttribute('aria-expanded', 'false');
  // The content of the folder of a third party is not in the list.
  await expect(row(page, 'dir:vendor')).not.toHaveAttribute('aria-expanded', /.*/);
  await row(page, 'dir:vendor').click();
  expect(await focused(page)).toBe('dir:vendor');
  expect(await shown(page)).toMatchObject({ open: before.open, sel: 'dir:vendor' });
  expect(await watched.all()).toEqual([]);
});

test('a person finds each folder of their repository, and sees why it has no part', async ({ page }) => {
  const file = pages().library;
  const watched = await watch(page, file);
  await open(page, file, '');
  const answers = {
    '.github/workflows': 'CI', bin: 'command line', 'resources/locales/fr': 'translations',
    tests: 'test code', tmp: 'empty', vendor: 'third-party code',
  };
  for (const [folder, reason] of Object.entries(answers)) {
    const found = page.locator('#aside .row').filter({ has: page.getByText(`${folder}/`, { exact: true }) });
    await expect(found, folder).toHaveCount(1);
    await expect(found.locator('.why'), folder).toBeVisible();
    await expect(found.locator('.why'), folder).toHaveText(reason);
  }
  // The rows have the order of the file list of GitHub.
  expect((await names(page)).filter((name) => !name.includes('/')).slice(1, 7)).toEqual(
    ['.gitignore', '.htaccess', 'ARCHITECTURE.md', 'README.md', 'composer.json', 'phpunit.xml'],
  );
  expect(await watched.all()).toEqual([]);
});

test('a row with two parts keeps each one on its name', async ({ page }) => {
  const file = pages().library;
  const watched = await watch(page, file);
  await open(page, file, '');
  const plugin = page.locator('#aside .row').filter({ hasText: 'plugins/Fines/' });
  await expect(plugin).toHaveCount(1);
  const parts = await plugin.locator('[data-step]').evaluateAll((nodes) => nodes.map((node) => [node.textContent, node.dataset.step]));
  expect(parts.map(([name]) => name)).toEqual(['plugins/', 'Fines/']);
  for (const [name, part] of parts) {
    await plugin.getByText(name, { exact: true }).click();
    expect((await shown(page)).sel).toBe(part);
    await expect(plugin).toHaveClass(/selected/);
  }
  expect(await watched.all()).toEqual([]);
});

test('a box of a part in a closed folder marks the folder row with the dashed line', async ({ page }) => {
  const file = pages().garden;
  const watched = await watch(page, file);
  await open(page, file, 'open=go-module:.');
  await page.locator('#map .box[data-part="go-package:internal/store"]').hover();
  await expect(row(page, 'dir:internal')).toHaveClass(/hint/);
  await row(page, 'dir:internal').locator('.chev').click();
  await page.locator('#map .box[data-part="go-package:internal/store"]').hover();
  await expect(row(page, 'go-package:internal/store')).toHaveClass(/lit/);
  await expect(row(page, 'dir:internal')).not.toHaveClass(/hint/);
  // A row marks its box too.
  await row(page, 'go-package:internal/api').hover();
  await expect(page.locator('#map .box[data-part="go-package:internal/api"]')).toHaveClass(/lit/);
  expect(await watched.all()).toEqual([]);
});

test('in the change view the removed folders are in their place, and a closed folder shows a change inside', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(page.locator('#aside .tmark')).toHaveCount(0);
  await goTo(page, 'view=change');
  expect((await keys(page)).slice(0, 4)).toEqual(['', 'dir:crates', 'crate:card-payments', 'crate:mail-links']);
  await expect(row(page, 'crate:mail-links')).toHaveClass(/removed/);
  await expect(row(page, 'dir:crates').locator('.tmark')).toHaveCount(0);
  await row(page, 'dir:crates').locator('.name').click();
  const mark = row(page, 'dir:crates').locator('.tmark');
  await expect(mark).toHaveText('~');
  await expect(mark).toHaveClass(/light/);
  await expect(mark).toHaveAttribute('title', '~ changed inside this folder');
  // The structure view has no mark and no removed row.
  await goTo(page, '');
  await expect(page.locator('#aside .tmark')).toHaveCount(0);
  await expect(row(page, 'crate:mail-links')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('in the change view a file with no box has its mark', async ({ page }) => {
  const file = pages().library;
  const watched = await watch(page, file);
  await open(page, file, 'view=change');
  await expect(row(page, 'dir:docs')).toHaveClass(/removed/);
  await expect(row(page, 'dir:docs').locator('.tmark')).toHaveText('−');
  await expect(row(page, 'dir:tests').locator('.tmark')).toHaveText('+');
  await expect(row(page, 'dir:config').locator('.tmark')).toHaveCount(0);
  await expect(row(page, '/README.md').locator('.tmark')).toHaveAttribute('title', '+ new');
  await goTo(page, '');
  await expect(row(page, 'dir:docs')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('in the impact view a closed folder shows that a part inside is used or uses', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, 'view=impact&open=dir:crates&sel=crate:shop-core');
  await expect(row(page, 'crate:shop-api').locator('.tmark')).toHaveText('▲');
  await row(page, 'dir:crates').locator('.chev').click();
  const mark = row(page, 'dir:crates').locator('.tmark');
  await expect(mark).toHaveText('▲');
  await expect(mark).toHaveClass(/light/);
  await expect(mark).toHaveAttribute('title', '▲ used by · inside this folder');
  expect(await watched.all()).toEqual([]);
});

test('the keys work on the folder rows: one Tab stop, Left and Right, Enter', async ({ page }) => {
  const file = pages().library;
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(page.locator('#aside .row[tabindex="0"]')).toHaveCount(1);
  await page.locator('#aside .row[tabindex="0"]').focus();
  await page.keyboard.press('ArrowDown');
  expect(await focused(page)).toBe('dir:.github/workflows');
  await page.keyboard.press('ArrowRight');
  await expect(row(page, 'dir:.github/workflows')).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('ArrowRight');
  expect(await focused(page)).toBe('/.github/workflows/checks.yml');
  // The focus shows the reason of a file; Enter changes nothing.
  await expect(row(page, '/.github/workflows/checks.yml').locator('.why')).toBeVisible();
  await page.keyboard.press('Enter');
  expect(await focused(page)).toBe('/.github/workflows/checks.yml');
  await page.keyboard.press('ArrowLeft');
  expect(await focused(page)).toBe('dir:.github/workflows');
  await page.keyboard.press('ArrowLeft');
  await expect(row(page, 'dir:.github/workflows')).toHaveAttribute('aria-expanded', 'false');
  // Enter on a folder row opens it and selects its quiet box, then closes it.
  await page.keyboard.press('Enter');
  await expect(row(page, 'dir:.github/workflows')).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('Enter');
  await expect(row(page, 'dir:.github/workflows')).toHaveAttribute('aria-expanded', 'false');
  expect((await shown(page)).sel).toBe('dir:.github/workflows');
  await expect(page.locator('#aside .row[tabindex="0"]')).toHaveCount(1);
  // The last row, and the first.
  await page.keyboard.press('End');
  expect(await focused(page)).toBe((await keys(page)).at(-1));
  await page.keyboard.press('Home');
  expect(await focused(page)).toBe('');
  expect(await watched.all()).toEqual([]);
});

test('the packages of a Go module follow their folders; the package of a folder with the module is a row under it', async ({ page }) => {
  const file = pages().garden;
  const watched = await watch(page, file);
  await open(page, file, '');
  expect(await keys(page)).toEqual(['', 'go-package:.', 'go-package:cmd/garden', 'dir:internal', 'go-module:tools/sync', '/garden.go', '/go.mod']);
  expect((await names(page)).slice(1)).toEqual(['.', 'cmd/garden/', 'internal/', 'tools/sync/', 'garden.go', 'go.mod']);
  await row(page, 'dir:internal').locator('.name').click();
  await row(page, 'go-package:internal/api').locator('.chev').click();
  await expect(row(page, 'go-package:internal/api/v2').locator('.name')).toHaveText('v2/');
  await row(page, 'go-module:tools/sync').locator('.chev').click();
  await expect(row(page, 'go-package:tools/sync')).toHaveAttribute('aria-level', '3');
  await expect(row(page, 'go-package:tools/sync/internal/plan/steps').locator('.name')).toHaveText('internal/plan/steps/');
  // A package at the top has a quiet box in the picture of the repository
  // (D759), so its row stays there.
  await row(page, 'go-package:cmd/garden').locator('.name').click();
  expect(await shown(page)).toMatchObject({ open: null, sel: 'go-package:cmd/garden' });
  await expect(row(page, '')).toHaveClass(/open/);
  expect(await watched.all()).toEqual([]);
});

test('the parts that are no folder are under one row below the tree', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  expect((await names(page)).slice(-3)).toEqual(['Outside the folder', 'shop-files', 'shop-production']);
  await row(page, '//').click();
  await expect(row(page, 'd1:shop-production')).toHaveCount(0);
  await expect(row(page, '//')).toHaveAttribute('aria-expanded', 'false');
  // A selected part opens the row above it.
  await goTo(page, 'sel=d1:shop-production');
  await expect(row(page, 'd1:shop-production')).toHaveClass(/selected/);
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
