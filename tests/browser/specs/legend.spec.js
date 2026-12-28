// The legend with no noise (12c, "The legend panel"; 12a, "The line of
// facts"; D184 to D187): the panel has only the marks of the view, the
// button `Legend` is always highlighted, the limits of the map are on the
// card of their part, and the impact view says what can break.

const { test, expect } = require('../support/test');
const { pages, secrets, snapshot, watch, open, goTo } = require('../support/page');
const { NAME } = require('../support/repo');
const { VERSION } = require('../support/service');

const legendItems = (page) => page.locator('#legend .legend-entries li').allTextContents();

test('the legend panel has only the marks of the view, and no list of limits', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(page.locator('#facts')).not.toContainText('did not look for');
  await page.click('#facts .legend-button');
  for (const view of ['structure', 'change', 'impact']) {
    await goTo(page, `view=${view}`);
    await expect(page.locator('#legend .legend-heading')).toHaveText(['Marks in this view']);
    await expect(page.locator('#legend')).not.toContainText('did not look for');
  }
  expect(await watched.all()).toEqual([]);
});

test('the legend says how many parts have no description only when the number is not 0', async ({ page }) => {
  // example-shop: 5 of its 30 code parts have no doc comment.
  const shop = pages().shop;
  const data = snapshot(shop);
  const code = data.now.parts.filter((part) => part.role === 'app' || part.role === 'inside');
  const none = code.filter((part) => !part.description).length;
  expect(none).toBeGreaterThan(0);
  await open(page, shop, '');
  await page.click('#facts .legend-button');
  const items = await legendItems(page);
  expect(items.at(-1)).toBe(`no description yetThe part has no description. This map has ${none} of ${code.length} parts with no description.`);
  // shelf: each part has a doc comment.
  await open(page, pages().shelf, '');
  await page.click('#facts .legend-button');
  expect((await legendItems(page)).join(' ')).not.toContain('no description');
  await expect(page.locator('#facts')).not.toContainText('no description');
});

test('the last line of the legend names the tool and the version of the view (D345)', async ({ page }) => {
  // The page of `open` and the page of `open --out`; the shared view is in
  // shared.spec.js.
  for (const file of [pages().shopLocal, pages().shop]) {
    const watched = await watch(page, file);
    await open(page, file, '');
    await page.click('#facts .legend-button');
    for (const view of ['structure', 'change', 'impact']) {
      await goTo(page, `view=${view}`);
      await expect(page.locator('#legend > :last-child')).toHaveText(`Version: ${NAME} ${VERSION}`);
      await expect(page.locator('#legend .legend-version')).toBeVisible();
    }
    expect(await watched.all()).toEqual([]);
  }
});

test('a page of an older committed map says so under the version line, and marks the button (D497)', async ({ page }) => {
  const older = secrets().olderMap;
  const line = `The map files in docs/${NAME}/ were made by ${NAME} ${older}. Run ${NAME} map or commit to update them.`;
  for (const file of [pages().olderMapLocal, pages().olderMap]) {
    const watched = await watch(page, file);
    await open(page, file, '');
    const button = page.locator('#facts .legend-button');
    await expect(button).toHaveClass(/\bolder\b/);
    await expect(button).toHaveAttribute('title', `The map files in docs/${NAME}/ are older than ${NAME} ${VERSION}`);
    await expect(button).toHaveAccessibleName('Legend');
    // The dot is in the colour of `not updated`, on a ring of the ground.
    const dot = await button.evaluate((node) => {
      const after = getComputedStyle(node, '::after');
      return [after.content, after.width, after.backgroundColor, after.borderTopColor];
    });
    const earth = await page.evaluate(() => {
      const probe = document.createElement('span');
      probe.style.color = 'var(--earth)';
      document.body.append(probe);
      const colour = getComputedStyle(probe).color;
      probe.remove();
      return colour;
    });
    expect(dot.slice(0, 3)).toEqual(['""', '8px', earth]);
    await button.click();
    for (const view of ['structure', 'change', 'impact']) {
      await goTo(page, `view=${view}`);
      await expect(page.locator('#legend .legend-version')).toHaveText(`Version: ${NAME} ${VERSION}`);
      await expect(page.locator('#legend > :last-child')).toHaveText(line);
      await expect(page.locator('#legend .legend-older')).toBeVisible();
      await expect(page.locator('#legend .legend-older code')).toHaveText([`docs/${NAME}/`, `${NAME} map`]);
      expect(await page.locator('#legend .legend-older').evaluate((node) => getComputedStyle(node).color)).toBe(earth);
    }
    expect(await watched.all()).toEqual([]);
  }
});

test('a page of a map of this version, or of no map, has no such line and no mark (D497)', async ({ page }) => {
  for (const file of [pages().shopLocal, pages().shop]) {
    await open(page, file, '');
    const button = page.locator('#facts .legend-button');
    await expect(button).not.toHaveClass(/\bolder\b/);
    expect(await button.getAttribute('title')).toBeNull();
    expect(await button.evaluate((node) => getComputedStyle(node, '::after').content)).toBe('none');
    await button.click();
    await expect(page.locator('#legend .legend-older')).toHaveCount(0);
    await expect(page.locator('#legend')).not.toContainText('was made by');
  }
});

test('the button Legend is always highlighted, and aria-expanded says if the panel shows', async ({ page }) => {
  await open(page, pages().shop, '');
  const button = page.locator('#facts .legend-button');
  const look = (node) => getComputedStyle(node).backgroundColor;
  const plain = await page.locator('#fit').evaluate(look);
  await expect(button).toHaveAttribute('aria-expanded', 'false');
  const closed = await button.evaluate(look);
  expect(closed).not.toBe(plain);
  expect(closed).toBe(await page.locator('#views [aria-selected="true"]').evaluate(look));
  await button.click();
  await expect(button).toHaveAttribute('aria-expanded', 'true');
  await expect(page.locator('#legend')).toBeVisible();
  expect(await button.evaluate(look)).not.toBe(plain);
  await button.click();
  await expect(button).toHaveAttribute('aria-expanded', 'false');
});

test('the impact view says what can break if you change the selected part', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, 'view=impact');
  const line = page.locator('#note .impact-line');
  await expect(page.locator('#note .help')).toHaveText('Select a part to see what can break if you change it.');
  await expect(line).toHaveCount(0);
  for (const [part, words] of [
    ['crate:shop-core', '▲ If you change shop-core, 5 parts that use it may break. It uses no other part in this picture.'],
    ['crate:shop-notify', '▲ If you change shop-notify, 1 part that uses it may break. ▼ It uses 1 part.'],
    ['crate:shop-admin', 'Nothing in this picture uses shop-admin. ▼ It uses 2 parts.'],
    ['go-module:tools/sync', 'Nothing in this picture uses tools/sync. It uses no other part in this picture.'],
  ]) {
    await goTo(page, `view=impact&sel=${part}`);
    await expect(line).toHaveText(words);
    await expect(page.locator('#note .help')).toHaveCount(0);
  }
  // The note is above the stage: it covers no part of the map.
  const note = await page.locator('#note').boundingBox();
  const stage = await page.locator('#stage').boundingBox();
  expect(note.y + note.height).toBeLessThanOrEqual(stage.y + 0.5);
  // Only the impact view says it.
  await goTo(page, 'sel=crate:shop-core');
  await expect(line).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('the card of a part shows the limits of the map in its code, and only there', async ({ page }) => {
  const file = pages().limits;
  const watched = await watch(page, file);
  await open(page, file, '');
  const limits = page.locator('.card .card-section.limits');
  const items = () => limits.locator('li').evaluateAll((nodes) => nodes.map((node) => [...node.children].map((child) => child.textContent)));
  // The binary of the crate (D366): the file of its root.
  await goTo(page, 'open=crate:shop-parse&sel=binary:src/bin/repair.rs');
  await expect(limits.locator('.card-heading')).toHaveText('Not looked for here');
  expect(await items()).toEqual([['files with a syntax error', 'src/bin/repair.rs']]);
  // It is the last section of the small card, after "Code" (12e).
  const top = (selector) => page.locator(selector).evaluate((node) => node.getBoundingClientRect().top);
  expect(await top('.card .card-section.limits')).toBeGreaterThan(await top('.card .card-section.code'));
  expect(await top('.card .card-section.code')).toBeGreaterThan(await top('.card .card-section.used-by'));
  await goTo(page, 'open=crate:shop-parse&sel=module:shop-parse::lexer');
  expect(await items()).toEqual([['files with a syntax error', 'src/lexer.rs']]);
  // The file of `parser`, not of the inline module `rules` in it.
  await goTo(page, 'open=crate:shop-parse&sel=module:shop-parse::parser');
  expect(await items()).toEqual([['files with a syntax error', 'src/parser.rs']]);
  for (const [open, part] of [['crate:shop-parse', 'module:shop-parse::format'], ['module:shop-parse::parser', 'module:shop-parse::parser::rules']]) {
    await goTo(page, `open=${open}&sel=${part}`);
    await expect(page.locator('.card')).toBeVisible();
    await expect(limits).toHaveCount(0);
  }
  expect(await watched.all()).toEqual([]);
});

// The ways to close the panel (12c, D1075), in the page of `open` and in the
// one of `open --out`; the shared page is in shared.spec.js.
const legend = (page) => page.locator('#legend');
const showLegend = async (page) => {
  await page.click('#facts .legend-button');
  await expect(legend(page)).toBeVisible();
};

// A point of the stage with nothing on it: no box, no line, no panel.
const emptyPoint = (page) => page.evaluate(() => {
  const { left, top, right, bottom } = document.querySelector('#stage').getBoundingClientRect();
  for (let y = top + 20; y < bottom - 20; y += 10) {
    for (let x = right - 20; x > left + 20; x -= 10) {
      if (document.elementFromPoint(x, y)?.id === 'map' && document.elementFromPoint(x - 60, y - 15)?.id === 'map') return { x, y };
    }
  }
  return null;
});

// A box of the map that the panel does not cover.
const freeBox = (page) => page.evaluate(() => {
  for (const box of document.querySelectorAll('#map .boxes > .box')) {
    const { x, y, width, height } = box.getBoundingClientRect();
    const at = { x: x + width / 2, y: y + 12 };
    if (height > 0 && document.elementFromPoint(at.x, at.y)?.closest('.box') === box) return { ...at, part: box.dataset.part };
  }
  return null;
});

for (const kind of ['shopLocal', 'shop']) {
  test(`Close in the panel closes it and the focus goes to the button Legend (${kind})`, async ({ page }) => {
    const watched = await watch(page, pages()[kind]);
    await open(page, pages()[kind], '');
    const button = page.locator('#facts .legend-button');
    const close = legend(page).getByRole('button', { name: 'Close', exact: true });
    await showLegend(page);
    await close.click();
    await expect(legend(page)).toBeHidden();
    await expect(button).toBeFocused();
    await expect(button).toHaveAttribute('aria-expanded', 'false');
    // With the keyboard; Escape from inside the panel keeps the focus too.
    for (const key of ['Enter', 'Escape']) {
      await page.keyboard.press('Enter');
      await expect(legend(page)).toBeVisible();
      await close.focus();
      await page.keyboard.press(key);
      await expect(legend(page)).toBeHidden();
      await expect(button).toBeFocused();
    }
    expect(await watched.all()).toEqual([]);
  });

  test(`a click on the map closes the panel and does its usual work (${kind})`, async ({ page }) => {
    await open(page, pages()[kind], '');
    await showLegend(page);
    const box = await freeBox(page);
    await page.mouse.click(box.x, box.y);
    await expect(legend(page)).toBeHidden();
    await expect(page.locator('#map .box.selected')).toHaveAttribute('data-part', box.part);
    // On the empty map: the selection goes away too.
    await showLegend(page);
    const point = await emptyPoint(page);
    await page.mouse.click(point.x, point.y);
    await expect(legend(page)).toBeHidden();
    await expect(page.locator('#map .box.selected')).toHaveCount(0);
  });
}

test('a drag, the wheel, a zoom, a click in the panel and a click in the tree keep it open', async ({ page }) => {
  await open(page, pages().shop, '');
  await showLegend(page);
  const view = () => page.locator('#map').getAttribute('viewBox');
  const from = await emptyPoint(page);
  const start = await view();
  await page.mouse.move(from.x, from.y);
  await page.mouse.down();
  await page.mouse.move(from.x - 60, from.y - 15, { steps: 4 });
  await page.mouse.up();
  expect(await view()).not.toBe(start);
  await expect(legend(page)).toBeVisible();
  // A press on a box that ends outside it is no click.
  const box = await freeBox(page);
  const empty = await emptyPoint(page);
  await page.mouse.move(box.x, box.y);
  await page.mouse.down();
  await page.mouse.move(empty.x, empty.y, { steps: 4 });
  await page.mouse.up();
  await expect(legend(page)).toBeVisible();
  const dragged = await view();
  await page.mouse.wheel(0, 120);
  await expect.poll(view).not.toBe(dragged);
  await expect(legend(page)).toBeVisible();
  await page.click('#size button >> nth=0');
  await expect(legend(page)).toBeVisible();
  await legend(page).locator('.legend-entries li').first().click();
  await legend(page).locator('.legend-heading').click();
  await page.locator('#aside .row').nth(1).click();
  await expect(legend(page)).toBeVisible();
});

test('Close stays in view when the panel scrolls, and the panel stays in a narrow window', async ({ page }) => {
  for (const size of [{ width: 1440, height: 380 }, { width: 800, height: 600 }, { width: 390, height: 700 }]) {
    await page.setViewportSize(size);
    await open(page, pages().shop, '');
    await showLegend(page);
    // A narrow window scrolls sideways (12a), for example to the button.
    await page.evaluate(() => window.scrollTo(300, 0));
    const scrolled = await legend(page).evaluate((node) => { node.scrollTop = node.scrollHeight; return node.scrollTop; });
    if (size.height === 380) expect(scrolled).toBeGreaterThan(0);
    const panel = await legend(page).boundingBox();
    const close = await legend(page).getByRole('button', { name: 'Close', exact: true }).boundingBox();
    expect(panel.x).toBeGreaterThanOrEqual(0);
    expect(panel.x + panel.width).toBeLessThanOrEqual(size.width);
    expect(panel.y).toBeGreaterThanOrEqual(0);
    expect(panel.y + panel.height).toBeLessThanOrEqual(size.height);
    expect(close.y).toBeGreaterThanOrEqual(panel.y);
    expect(close.y + close.height).toBeLessThanOrEqual(panel.y + 60);
    expect(await page.evaluate(({ x, y }) => document.elementFromPoint(x, y).textContent, { x: close.x + close.width / 2, y: close.y + close.height / 2 })).toBe('Close');
    await legend(page).getByRole('button', { name: 'Close', exact: true }).click();
    await expect(legend(page)).toBeHidden();
  }
});
