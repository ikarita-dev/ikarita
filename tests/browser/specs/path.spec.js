// The path in place of "level" (D210, D241), the green `N inside` (D211),
// the chips (D242), and the click that goes through a folder with only one
// folder in it (19d, need 13; D243).

const { test, expect } = require('../support/test');
const { pages, snapshot, canonical, open, goTo, selectBox, shown } = require('../support/page');
const { NAME } = require('../support/repo');

const WEB = 'js-app:web';
const SRC = 'js-folder:web/src';
const APP = 'js-folder:web/src/app';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const inside = (page, part) => box(page, part).locator('.inside');
const crumbs = (page) => page.locator('#path .crumb').allTextContents();
const focused = (page) => page.evaluate(() => document.activeElement.dataset.part || null);

test('a click on a part whose only content is a folder goes to the content of that folder', async ({ page }) => {
  await open(page, pages().jsSteps);
  await inside(page, WEB).click();
  expect(await shown(page)).toMatchObject({ open: APP, sel: null, hash: `open=${APP}` });
  expect(await crumbs(page)).toEqual(['repository shop', 'Vite website web', 'folder src', 'folder app']);
  await expect(page.locator('#aside .row.open')).toHaveAttribute('data-key', APP);
  await expect(page.locator('#live')).toHaveText('folder app, 2 parts inside');
  // Back goes to the click, and Forward to the content again.
  await page.goBack();
  await expect(box(page, WEB)).toBeVisible();
  expect((await shown(page)).open).toBe(null);
  await page.goForward();
  await expect(box(page, APP)).toHaveClass(/open-part/);
});

test('the double click, the card and the tree go the same way', async ({ page }) => {
  await open(page, pages().jsSteps);
  await box(page, WEB).locator('.label').dblclick();
  expect((await shown(page)).open).toBe(APP);
  await open(page, pages().jsSteps, 'view=impact');
  await selectBox(page, WEB);
  await page.locator('.card .card-button.primary').click();
  expect(await shown(page)).toMatchObject({ open: APP, view: 'impact' });
  await open(page, pages().jsSteps, 'open=');
  await page.locator(`.tree .row[data-key="${WEB}"]`).focus();
  await page.keyboard.press('Enter');
  expect((await shown(page)).open).toBe(APP);
});

test('Escape goes back to the box of the click, and a step of the path shows that step', async ({ page }) => {
  await open(page, pages().jsSteps);
  await inside(page, WEB).click();
  await page.keyboard.press('Escape');
  expect((await shown(page)).open).toBe(null);
  expect(await focused(page)).toBe(WEB);
  // The middle step of the path shows the step itself, one Escape above
  // the next one.
  await inside(page, WEB).click();
  await page.locator('#path .crumb', { hasText: 'src' }).click();
  expect((await shown(page)).open).toBe(SRC);
  await inside(page, APP).click();
  expect((await shown(page)).open).toBe(APP);
  await page.keyboard.press('Escape');
  expect((await shown(page)).open).toBe(SRC);
  expect(await focused(page)).toBe(APP);
  // A link to the content has no click: Escape goes to the box that a
  // click would go through.
  await open(page, pages().jsSteps, `open=${APP}`);
  await page.reload();
  await page.keyboard.press('Escape');
  expect((await shown(page)).open).toBe(null);
  expect(await focused(page)).toBe(WEB);
});

test('a part with one part in it still opens itself', async ({ page }) => {
  const data = snapshot(pages().shop);
  const only = data.levels.filter((item) => item.open !== null && item.data.parts.length === 1);
  expect(only.length).toBeGreaterThan(0);
  for (const item of only) {
    // The level whose picture has the box: a folder of the page can hold
    // a top part (crate:shop-admin and its binary, D366).
    const parent = data.levels.find((level) => level.places.boxes.some((place) => place.part === item.open)).open;
    await open(page, pages().shop, canonical({ open: parent }, data.homeOpen));
    await inside(page, item.open).click();
    expect((await shown(page)).open).toBe(item.open);
  }
});

test('no text, tip or label of the page has the word "level"', async ({ page }) => {
  for (const name of ['shop', 'jsSteps', 'limits']) {
    const data = snapshot(pages()[name]);
    await open(page, pages()[name], 'open=');
    await page.click('#facts .legend-button');
    for (const { open: part, places } of data.levels) {
      for (const view of ['structure', 'change', 'impact']) {
        const { part: sel } = places.boxes.find((place) => !place.changeOnly);
        await goTo(page, canonical({ view, open: part, sel: view === 'change' ? null : sel }, data.homeOpen));
        const found = await page.evaluate(() => {
          const texts = [document.title, document.body.textContent];
          for (const node of document.querySelectorAll('[title], [aria-label]')) texts.push(node.getAttribute('title'), node.getAttribute('aria-label'));
          for (const script of document.querySelectorAll('script')) texts[1] = texts[1].replace(script.textContent, '');
          return texts.filter(Boolean).flatMap((text) => text.match(/.{0,40}\blevels?\b.{0,40}/gi) || []);
        });
        expect(found, `${name} ${view} ${part}`).toEqual([]);
      }
    }
  }
  await goTo(page, 'open=crate:none');
  await expect(page.locator('#note .notice')).not.toContainText('level');
});

test('the head of the first picture is the name of the repository and its number of parts, and the path row has the repository (20b)', async ({ page }) => {
  await open(page, pages().jsSteps);
  await expect(page.locator('#map .frame-head')).toHaveText('shop · 2 parts');
  await expect(page.locator('#map .path-box .label')).toHaveText(['shop']);
  await expect(page.locator('#title')).toHaveCount(0);
  expect(await page.title()).toBe(`${NAME} — shop`);
  await expect(page.locator('#path')).toHaveText('repository shop');
  await expect(page.locator('#path .crumb')).toHaveAttribute('title', 'Go to the top of the repository');
});

test('"N inside" is green in ink and the strong accent in paper, with contrast in each view', async ({ page }) => {
  const contrast = () => page.locator('#map .inside').evaluateAll((all) => {
    const canvas = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    const light = (color) => {
      canvas.clearRect(0, 0, 1, 1);
      canvas.fillStyle = color;
      canvas.fillRect(0, 0, 1, 1);
      const [r, g, b] = [...canvas.getImageData(0, 0, 1, 1).data].map((value) => {
        const part = value / 255;
        return part <= 0.04045 ? part / 12.92 : ((part + 0.055) / 1.055) ** 2.4;
      });
      return 0.2126 * r + 0.7152 * g + 0.0722 * b;
    };
    return Math.min(...all.map((node) => {
      const style = getComputedStyle(node);
      const [a, b] = [light(style.color), light(style.backgroundColor)];
      return (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    }));
  });
  for (const [ground, color] of [['ink', 'rgb(34, 197, 94)'], ['paper', 'rgb(24, 84, 168)']]) {
    await open(page, pages().shop, 'open=dir:crates');
    await page.click(`#ground [data-ground="${ground}"]`);
    for (const view of ['structure', 'change', 'impact']) {
      await page.click(`#views [data-view="${view}"]`);
      if (view === 'impact') await selectBox(page, 'crate:shop-core');
      await expect(page.locator('#map .inside').first()).toHaveCSS('color', color);
      expect(await contrast()).toBeGreaterThan(4.5);
    }
  }
});

test('a chip shows only an output that the word does not say', async ({ page }) => {
  await open(page, pages().jsServed, 'open=');
  await expect(box(page, WEB).locator('.kind')).toHaveText('Vite website');
  await expect(box(page, WEB).locator('.chip')).toHaveCount(0);
  await expect(box(page, 'crate:shop-worker').locator('.chip').first()).toBeVisible();
  await selectBox(page, WEB);
  await expect(page.locator('.card .card-kind .chip')).toHaveCount(0);
  await open(page, pages().jsSteps);
  await expect(box(page, 'js-app:money').locator('.l1')).toHaveText('library');
});

test('a path box above the open part goes to its picture, and the last path box is the open part (20b)', async ({ page }) => {
  await open(page, pages().shop, 'open=module:shop-api::routes');
  await expect(page.locator('#map .path-box .label')).toHaveText(['repo', 'crates/', 'shop-api', 'routes']);
  await expect(page.locator('#map .path-box.open-part')).toHaveAttribute('data-part', 'module:shop-api::routes');
  await expect(page.locator('#map .path-box.crumb')).toHaveCount(3);
  await expect(page.locator('#map .frame-head')).toHaveText('module routes · 3 inside');
  await expect(page.locator('#map path.contains')).toHaveCount(4);
  expect(await page.title()).toBe(`${NAME} — repo › crates/ › shop-api › routes`);
  await page.locator('#map .path-box.crumb').nth(2).click();
  expect(await shown(page)).toMatchObject({ open: 'crate:shop-api', sel: null });
  await page.locator('#map .path-box.open-part').click();
  expect(await shown(page)).toMatchObject({ open: 'crate:shop-api', sel: 'crate:shop-api' });
  await page.locator('#map .path-box.crumb').nth(1).click();
  expect(await shown(page)).toMatchObject({ open: 'dir:crates', sel: null });
  await expect(page.locator('#map .frame-head')).toHaveText('crates/ · 6 inside');
  expect(await page.title()).toBe(`${NAME} — repo › crates/`);
  await page.locator('#map .path-box.crumb').first().click();
  expect(await shown(page)).toMatchObject({ open: null, sel: null });
});
