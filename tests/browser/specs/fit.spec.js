// The fit counts only what the view shows (12b, "The fit"; D171): the room
// of the boxes that only the change view shows (a removed part has a place
// of its own after the other parts, D92) leaves no empty band under the
// boxes in the structure view and the impact view. The places do not
// change. The space left is the 8 px of the fit and the margin of the
// picture itself (about 40 px here; the band was 153 px).

const { test, expect } = require('@playwright/test');
const { pages, watch, open, goTo } = require('../support/page');

// The space in px between the lowest box that shows and the top of the
// line of facts, and between the right side of the rightmost box and the
// right side of the stage.
const gaps = (page) => page.evaluate(() => {
  const boxes = [...document.querySelectorAll('#map .box .shape')].map((shape) => shape.getBoundingClientRect());
  const facts = document.getElementById('facts').getBoundingClientRect();
  const stage = document.getElementById('stage').getBoundingClientRect();
  return {
    below: facts.top - Math.max(...boxes.map((box) => box.bottom)),
    right: stage.right - Math.max(...boxes.map((box) => box.right)),
    left: Math.min(...boxes.map((box) => box.left)) - stage.left,
  };
});
// The picture of the folder `crates/` of example-shop: the crates and the
// removed crate (20a).
const CRATES = 'open=dir:crates';
const boxPlace = (page, part) => page.locator(`#map .box[data-part="${part}"]`).evaluate((node) => node.getAttribute('transform'));

test('the fit of the structure view and the impact view leaves no band for the parts of the change view', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  // A stage that is low and wide: the height of the level sets the scale.
  await page.setViewportSize({ width: 1600, height: 640 });
  await open(page, file, CRATES);
  // The level has a removed part (`example-shop-before`), drawn only in
  // the change view.
  for (const view of [CRATES, `view=impact&${CRATES}`]) {
    if (view !== CRATES) await goTo(page, view);
    await page.click('#fit');
    const { below } = await gaps(page);
    expect(below, `the space under the boxes in "${view}"`).toBeLessThan(50);
  }
  const place = await boxPlace(page, 'crate:shop-api');
  // The change view after its own fit shows its removed part too, and the
  // boxes keep their places in the picture.
  await goTo(page, `view=change&${CRATES}`);
  await page.click('#fit');
  await expect(page.locator('#map .box[data-part="crate:shop-legacy-export"]')).toHaveCount(1);
  const { below } = await gaps(page);
  expect(below).toBeGreaterThanOrEqual(0);
  expect(below).toBeLessThan(50);
  expect(await boxPlace(page, 'crate:shop-api')).toBe(place);
  expect(await watched.all()).toEqual([]);
});

// While the picture is at the size and place of an automatic fit, a change
// of the view fits again for the new view; after the reader moved or sized
// it, nothing moves; `Fit` makes it automatic again (12b, "The fit"; D171).

const viewBox = (page) => page.locator('#map').getAttribute('viewBox');
// The place of a box in the window, rounded to 0.1 px, and the scale.
// It waits two frames: the stage follows a new note in the next frame.
const screenPlace = (page) => page.evaluate(() => new Promise((resolve) => {
  requestAnimationFrame(() => requestAnimationFrame(() => {
    const matrix = document.querySelector('#map .box[data-part="crate:shop-api"]').getScreenCTM();
    resolve({ x: Math.round(matrix.e * 10) / 10, y: Math.round(matrix.f * 10) / 10, percent: document.getElementById('percent').textContent });
  }));
}));
const expectSame = (now, before, label) => {
  expect(now.percent, label).toBe(before.percent);
  expect(Math.abs(now.x - before.x), label).toBeLessThanOrEqual(0.5);
  expect(Math.abs(now.y - before.y), label).toBeLessThanOrEqual(0.5);
};
const tab = (page, view) => page.click(`#views [data-view="${view}"]`);
// Each box that shows is in the stage, above the line of facts.
async function allShown(page) {
  const { below, right, left } = await gaps(page);
  return below >= 0 && right >= 0 && left >= 0;
}

test('a change of the view fits again while the picture is at its automatic fit, in both directions', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.setViewportSize({ width: 1100, height: 600 });
  await open(page, file, CRATES);
  const structure = await viewBox(page);
  await tab(page, 'change');
  await expect(page.locator('#map .box[data-part="crate:shop-legacy-export"]')).toHaveCount(1);
  expect(await allShown(page)).toBe(true);
  expect((await gaps(page)).below).toBeLessThan(50);
  await tab(page, 'structure');
  expect(await viewBox(page)).toBe(structure);
  await tab(page, 'impact');
  expect(await viewBox(page)).toBe(structure);
  expect(await watched.all()).toEqual([]);
});

test('after the reader moved or sized the picture, a change of the view and a new size of the window move nothing; Fit makes it automatic again', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.setViewportSize({ width: 1100, height: 600 });
  await open(page, file, CRATES);
  for (const action of ['wheel', 'button', 'drag']) {
    await page.click('#fit');
    if (action === 'wheel') {
      await page.mouse.move(500, 520);
      await page.mouse.wheel(0, 60);
    } else if (action === 'button') {
      await page.click('#smaller');
    } else {
      await page.mouse.move(500, 520);
      await page.mouse.down();
      await page.mouse.move(540, 500, { steps: 4 });
      await page.mouse.up();
    }
    // The note of the change view changes the stage, not the place of a
    // box in the window, nor the scale.
    const moved = await screenPlace(page);
    await tab(page, 'change');
    expectSame(await screenPlace(page), moved, action);
    await tab(page, 'structure');
    expectSame(await screenPlace(page), moved, action);
  }
  // A new size of the window keeps the scale and the place of the reader.
  const percent = await page.locator('#percent').textContent();
  await page.setViewportSize({ width: 1200, height: 640 });
  await page.evaluate(() => new Promise((resolve) => { requestAnimationFrame(() => requestAnimationFrame(resolve)); }));
  expect(await page.locator('#percent').textContent()).toBe(percent);
  // Fit: automatic again.
  await page.click('#fit');
  await tab(page, 'change');
  expect(await allShown(page)).toBe(true);
  // At the automatic fit, a new size of the window fits again.
  const fitted = await page.locator('#percent').textContent();
  await page.setViewportSize({ width: 1600, height: 900 });
  await expect(page.locator('#percent')).not.toHaveText(fitted);
  expect(await allShown(page)).toBe(true);
  expect(await watched.all()).toEqual([]);
});

test('a start in the change view with a selected part fits and shows the box; a change of the view fits again and shows it at the left of the card', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.setViewportSize({ width: 1100, height: 600 });
  await open(page, file, 'view=change&sel=crate:shop-legacy-export');
  const box = page.locator('#map .box[data-part="crate:shop-legacy-export"] .shape');
  const cardLeft = async () => (await page.locator('.card').boundingBox()).x;
  const facts = async () => (await page.locator('#facts').boundingBox()).y;
  let place = await box.boundingBox();
  expect(place.x + place.width).toBeLessThanOrEqual(await cardLeft());
  expect(place.y + place.height).toBeLessThanOrEqual(await facts());
  // The selected part of now stays selected in the other view.
  await page.locator('#map .box[data-part="crate:shop-cli"] .shape').click({ position: { x: 40, y: 20 } });
  await tab(page, 'impact');
  await expect(page.locator('#map .box.selected')).toHaveAttribute('data-part', 'crate:shop-cli');
  place = await page.locator('#map .box[data-part="crate:shop-cli"] .shape').boundingBox();
  expect(place.x + place.width).toBeLessThanOrEqual(await cardLeft());
  expect(place.y).toBeGreaterThanOrEqual((await page.locator('#stage').boundingBox()).y);
  expect(await watched.all()).toEqual([]);
});

// A move that the page makes itself (the move that shows a selected box)
// does not end the automatic fit: only the reader does (12b, "The fit";
// D191). So after a selection moved the picture, a change of the view
// fits again, as `Fit` does.
const rightmost = (page) => page.evaluate(() => {
  const boxes = [...document.querySelectorAll('#map .box')];
  const right = (box) => box.querySelector('.shape').getBoundingClientRect().right;
  return boxes.reduce((a, b) => (right(b) > right(a) ? b : a)).dataset.part;
});

test('after a selection moved the picture, a change of the view fits again', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.setViewportSize({ width: 1100, height: 600 });
  for (const [from, to] of [[CRATES, 'change'], [CRATES, 'impact'], [`view=change&${CRATES}`, 'structure']]) {
    await open(page, file, from);
    // The rightmost box is under the card when it opens: the page moves
    // the picture to show it.
    const part = await rightmost(page);
    const before = await viewBox(page);
    await page.locator(`#map .box[data-part="${part}"] .shape`).click({ position: { x: 20, y: 10 } });
    await expect(page.locator('.card')).toBeVisible();
    expect(await viewBox(page), `${from} → ${to}: the selection moves the picture`).not.toBe(before);
    await tab(page, to);
    const shown = await viewBox(page);
    await page.click('#fit');
    expect(await viewBox(page), `${from} → ${to}`).toBe(shown);
  }
  // After a move of the reader, the move of a selection does not make the
  // picture automatic: a change of the view moves nothing.
  await open(page, file, CRATES);
  await page.mouse.move(500, 520);
  await page.mouse.wheel(0, 60);
  await page.locator(`#map .box[data-part="${await rightmost(page)}"] .shape`).click({ position: { x: 20, y: 10 } });
  await expect(page.locator('.card')).toBeVisible();
  const moved = await screenPlace(page);
  await tab(page, 'change');
  expectSame(await screenPlace(page), moved, 'after the wheel and a selection');
  expect(await watched.all()).toEqual([]);
});

// 20b, "The fit in the window": a small picture fits up to 150 %, and the
// stage has no title of the first picture above the picture.
test('a small picture fits up to 150 %', async ({ page }) => {
  await open(page, pages().jsSteps, '');
  await expect(page.locator('#percent')).toHaveText('150%');
  await expect(page.locator('#title')).toHaveCount(0);
});

// A chip of line 1 and a badge of line 4 show whole or not at all: an app
// with two outputs had the chip `website` cut at the right side (D677).
test('a chip or a badge that does not fit in its box does not show, and none is cut', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, CRATES);
  const rows = await page.evaluate(() => [...document.querySelectorAll('#map .box:not(.path-box)')].flatMap((box) => {
    const found = [];
    for (const [row, cls, words] of [['.l1', 'chip', ['library', 'website', 'binary']], ['.badges', 'badge', ['REST', 'MCP', 'UTCP', 'CLI', 'Worker', 'Desktop', 'Page']]]) {
      const line = box.querySelector(row);
      if (!line) continue;
      const kind = [...line.children].map((child) => child.textContent);
      for (const word of words) {
        const chip = document.createElement('span');
        chip.className = cls;
        chip.textContent = word;
        line.append(chip);
      }
      const side = line.getBoundingClientRect();
      const states = [...line.children].filter((child) => !child.hidden).map((child) => {
        const place = child.getBoundingClientRect();
        const whole = place.left >= side.left - 0.5 && place.right <= side.right + 0.5
          && place.top >= side.top - 1 && place.bottom <= side.bottom + 1;
        const away = place.top >= side.bottom - 0.5;
        return whole ? 'whole' : away ? 'away' : 'cut';
      });
      found.push({ part: box.dataset.part, row, kind, states });
    }
    return found;
  }));
  expect(rows.length).toBeGreaterThan(4);
  for (const { part, row, kind, states } of rows) {
    expect(states, `${part} ${row}`).not.toContain('cut');
    expect(states[0], `the first of ${part} ${row} (${kind})`).toBe('whole');
  }
  // The case is real: some of them have no room.
  expect(rows.some(({ states }) => states.includes('away'))).toBe(true);
  expect(await watched.all()).toEqual([]);
});
