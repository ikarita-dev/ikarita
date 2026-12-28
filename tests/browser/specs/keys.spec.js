// The keys (12f, "The keys"; 12d, "A click, a double click and the keys";
// 12g, "Other tests of the page"): Escape in each of its steps, the keys
// of the tree, and the order of Tab.

const { test, expect } = require('../support/test');
const { pages, watch, open, shown } = require('../support/page');

test('Escape takes one step at a time: the legend, the large card, the selection, the level', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, 'open=crate:shop-api&sel=module:shop-api::auth');
  // 1. The legend panel shows: Escape closes it.
  await page.click('#facts .legend-button');
  await expect(page.locator('#legend')).toBeVisible();
  await page.keyboard.press('Escape');
  await expect(page.locator('#legend')).toBeHidden();
  // A large card closes the legend panel and makes the stage inert (12e).
  await page.click('#facts .legend-button');
  await page.click('.card-size:not(.card-fold)');
  await expect(page.locator('.card')).toHaveClass(/large/);
  await expect(page.locator('#legend')).toBeHidden();
  await expect(page.locator('#map')).toHaveJSProperty('inert', true);
  // 2. The card is large: Escape makes it small.
  await page.keyboard.press('Escape');
  await expect(page.locator('.card')).not.toHaveClass(/large/);
  await expect(page.locator('#map')).toHaveJSProperty('inert', false);
  // 3. A part is selected: Escape removes the selection.
  await page.keyboard.press('Escape');
  expect(await shown(page)).toMatchObject({ open: 'crate:shop-api', sel: null, hash: 'open=crate:shop-api' });
  await expect(page.locator('.card')).toBeHidden();
  // 4. A part is open: Escape goes to the picture that holds it, the
  // folder `crates/` (20a), then to the first picture.
  await page.keyboard.press('Escape');
  expect(await shown(page)).toMatchObject({ open: 'dir:crates', sel: null, hash: 'open=dir:crates' });
  // The focus goes to the box of the part that was open.
  expect(await page.evaluate(() => document.activeElement.dataset.part)).toBe('crate:shop-api');
  await page.keyboard.press('Escape');
  expect(await shown(page)).toMatchObject({ open: null, sel: null, hash: '' });
  expect(await page.evaluate(() => document.activeElement.dataset.part)).toBe('dir:crates');
  // No step applies: nothing changes.
  await page.keyboard.press('Escape');
  expect(await shown(page)).toMatchObject({ open: null, sel: null, hash: '' });
  expect(await watched.all()).toEqual([]);
});

const focused = (page) => page.evaluate(() => document.activeElement.dataset.key);

test('the keys of the tree move the focus, expand, open and show', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  const rows = async () => page.locator('#aside .row').evaluateAll((nodes) => nodes.map((node) => node.dataset.key));
  // One Tab stop: the row of the repository at home.
  await expect(page.locator('#aside .row[tabindex="0"]')).toHaveCount(1);
  await page.locator('#aside .row[tabindex="0"]').focus();
  expect(await focused(page)).toBe('');
  const top = await rows();
  // The folder above the crates is open (D756); the order is the one of
  // GitHub (D750); the data stores are outside the folder.
  expect(top.slice(1)).toEqual(['dir:crates', 'crate:shop-admin', 'crate:shop-api', 'crate:shop-cli', 'crate:shop-core', 'crate:shop-notify', 'crate:shop-store', 'go-module:tools/sync', '/Cargo.toml', '//', 'r2:shop-files', 'd1:shop-production']);
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  expect(await focused(page)).toBe('crate:shop-api');
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#aside .row[data-key="crate:shop-api"]')).toHaveAttribute('aria-expanded', 'true');
  await page.keyboard.press('ArrowRight');
  expect(await focused(page)).toBe('dir:crates/shop-api/src');
  await page.keyboard.press('ArrowLeft');
  expect(await focused(page)).toBe('crate:shop-api');
  await page.keyboard.press('ArrowLeft');
  await expect(page.locator('#aside .row[data-key="crate:shop-api"]')).toHaveAttribute('aria-expanded', 'false');
  await page.keyboard.press('End');
  expect(await focused(page)).toBe('d1:shop-production');
  await page.keyboard.press('ArrowUp');
  expect(await focused(page)).toBe('r2:shop-files');
  await page.keyboard.press('ArrowDown');
  // Enter on a part with no parts inside shows it: its level, selected.
  await page.keyboard.press('Enter');
  expect(await shown(page)).toMatchObject({ open: null, sel: 'd1:shop-production', hash: 'sel=d1:shop-production' });
  await page.keyboard.press('Home');
  expect(await focused(page)).toBe('');
  // Enter on a part with parts inside opens it, and the focus goes to the
  // box of the open part.
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  expect(await shown(page)).toMatchObject({ open: 'crate:shop-api', sel: null, hash: 'open=crate:shop-api' });
  expect(await page.evaluate(() => document.activeElement.dataset.part)).toBe('crate:shop-api');
  // Enter on the row of the repository goes to level 1.
  await page.locator('#aside .row[data-key=""]').focus();
  await page.keyboard.press('Enter');
  expect(await shown(page)).toMatchObject({ open: null, hash: '' });
  expect(await watched.all()).toEqual([]);
});

test('Tab goes through the bar, the tree, the boxes and the size controls in order', async ({ page, browserName }) => {
  // WebKit on macOS reaches only the form controls with Tab, as Safari
  // does with the setting of the system; Linux has no such setting.
  test.skip(browserName === 'webkit' && process.platform === 'darwin', 'Tab of WebKit on macOS skips the links');
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  const boxes = await page.locator('#map .box').evaluateAll((nodes) => nodes.map((node) => `box ${node.dataset.part}`));
  const expected = ['home', 'parts', 'repository repo', 'Structure', 'Change', 'Impact', 'share', 'ink', 'paper', 'tree', ...boxes, 'Legend', 'smaller', 'larger', 'fit'].slice(0, 23);
  const stops = [];
  await page.locator('body').focus();
  for (let at = 0; at < expected.length; at += 1) {
    await page.keyboard.press('Tab');
    stops.push(await page.evaluate(() => {
      const node = document.activeElement;
      if (node.closest('#aside')) return 'tree';
      if (node.closest('#map')) return node.dataset.part ? `box ${node.dataset.part}` : `map ${node.tagName} ${node.getAttribute('class')}`;
      return node.id || node.textContent.trim();
    }));
  }
  expect(stops).toEqual(expected);
  expect(await watched.all()).toEqual([]);
});
