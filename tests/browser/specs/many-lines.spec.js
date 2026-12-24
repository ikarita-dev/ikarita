// A picture with many lines (12b, "A picture with many lines") and the
// answer of the impact view (12c, "The impact view"): which lines show at
// rest, at the pointer, with the focus and with a selection. The folder of
// the crates of example-fleet has 140 lines.

const { test, expect } = require('@playwright/test');
const { pages, watch, open } = require('../support/page');

const FOLDER = 'open=dir:crates';
const HELP = 'Select a part to see its lines.';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

async function goTo(page, text) {
  await page.evaluate((hash) => { window.location.hash = hash; }, text);
}

// The lines that show, as `from → to`, and the strength of each one.
function shown(page) {
  return page.locator('#map .line').evaluateAll((lines) => lines
    .filter((line) => getComputedStyle(line).display !== 'none')
    .map((line) => ({
      name: [line.dataset.from, line.dataset.to].map((part) => part.replace('crate:fleet-', '')).join(' → '),
      from: line.dataset.from,
      to: line.dataset.to,
      strength: Number(getComputedStyle(line).opacity),
    })));
}
const touches = (part) => (line) => line.from === part || line.to === part;

test('the structure of a folder with many lines is faint at rest, and shows the lines of one part', async ({ page }) => {
  const file = pages().fleet;
  const watched = await watch(page, file);
  await open(page, file, FOLDER);
  await expect(page.locator('#note .help')).toHaveText(HELP);
  const rest = await shown(page);
  expect(rest.length).toBe(140);
  expect(new Set(rest.map((line) => line.strength))).toEqual(new Set([0.13]));
  const own = rest.filter(touches('crate:fleet-tracking')).map((line) => line.name).sort();
  const only = async () => {
    const lines = await shown(page);
    expect(new Set(lines.map((line) => line.strength))).toEqual(new Set([1]));
    expect(lines.map((line) => line.name).sort()).toEqual(own);
  };

  await box(page, 'crate:fleet-tracking').hover();
  await only();
  await page.mouse.move(2, 2);
  expect((await shown(page)).length).toBe(140);

  // The focus of the keyboard; the pointer of the mouse takes it for a
  // time, and gives it back.
  await page.keyboard.press('Tab');
  await box(page, 'crate:fleet-tracking').focus();
  await only();
  await box(page, 'crate:fleet-types').hover();
  expect((await shown(page)).every(touches('crate:fleet-types'))).toBe(true);
  await page.mouse.move(2, 2);
  await only();

  // A selection, as a tap on a touch screen gives it.
  await goTo(page, `${FOLDER}&sel=crate:fleet-tracking`);
  await page.evaluate(() => document.activeElement.blur());
  await only();
  await expect(page.locator('#note .help')).toHaveText(HELP);
  expect(await watched.all()).toEqual([]);
});

test('a picture with few lines keeps its lines at rest', async ({ page }) => {
  await open(page, pages().fleet, 'open=crate:fleet-api');
  await expect(page.locator('#note .help')).toHaveCount(0);
  const lines = await shown(page);
  expect(lines.length).toBeGreaterThan(0);
  expect(new Set(lines.map((line) => line.strength))).toEqual(new Set([0.55]));
});

test('the impact of a part shows its own lines, and a box shows its way to it', async ({ page }) => {
  const file = pages().fleet;
  const watched = await watch(page, file);
  await open(page, file, `view=impact&${FOLDER}&sel=crate:fleet-events`);
  const places = () => page.locator('#map .box').evaluateAll((boxes) => boxes.map((node) => [node.dataset.part, node.getAttribute('transform')]).sort());
  const before = await places();
  const direct = await shown(page);
  expect(direct.length).toBeGreaterThan(0);
  expect(direct.every(touches('crate:fleet-events'))).toBe(true);

  // An indirect box has the sign only; its label says the way in words.
  const indirect = page.locator('#map .box.i-usedby.indirect').first();
  await expect(indirect.locator('.mark-word')).toHaveText('▲');
  const part = await indirect.getAttribute('data-part');
  const label = await indirect.getAttribute('aria-label');
  const words = label.match(/▲ used by · indirect: (.+)$/)[1].split(' → ');
  expect(words.length).toBeGreaterThan(2);
  expect(words[words.length - 1]).toBe('fleet-events');
  expect(await indirect.locator(':scope > title').textContent()).toBe(label);
  const steps = words.slice(1).map((name, at) => `${words[at]} → ${name}`.replaceAll('fleet-', ''));

  const way = async () => {
    const strong = (await shown(page)).filter((line) => line.strength === 1);
    expect(strong.map((line) => line.name)).toEqual(expect.arrayContaining(steps));
    // Each line of a way is on one: it starts at the box or at the end of
    // another line, and each part of the ways has the look of the pointer.
    for (const line of strong) {
      expect(line.from === part || strong.some((other) => other.to === line.from), line.name).toBe(true);
      expect(line.to === 'crate:fleet-events' || strong.some((other) => other.from === line.to), line.name).toBe(true);
      await expect(box(page, line.from)).toHaveClass(/\blit\b/);
    }
  };
  await indirect.hover();
  await way();
  await page.mouse.move(2, 2);
  expect(await shown(page)).toEqual(expect.arrayContaining(direct));
  expect((await shown(page)).length).toBe(direct.length);
  await page.keyboard.press('Tab');
  await indirect.focus();
  await way();

  // The same places as in the structure (D38).
  await goTo(page, FOLDER);
  await expect(page.locator('#map')).toHaveClass(/view-structure/);
  await expect.poll(places).toEqual(before);
  expect(await watched.all()).toEqual([]);
});

test('the parts that the selected part needs are quieter than the parts that can break', async ({ page }) => {
  await open(page, pages().fleet, `view=impact&${FOLDER}&sel=crate:fleet-tracking`);
  const look = (cls) => page.locator(`#map .box.${cls}`).first().evaluate((node) => ({
    fill: getComputedStyle(node.querySelector('.shape')).fill,
    opacity: getComputedStyle(node).opacity,
  }));
  const [usedBy, uses, far] = [await look('i-usedby.direct'), await look('i-uses.direct'), await look('i-uses.indirect')];
  expect(uses.fill).not.toBe(usedBy.fill);
  expect([usedBy.opacity, uses.opacity, far.opacity]).toEqual(['1', '1', '0.4']);
  const lines = await shown(page);
  expect(new Set(lines.filter((line) => line.to === 'crate:fleet-tracking').map((line) => line.strength))).toEqual(new Set([1]));
  expect(new Set(lines.filter((line) => line.from === 'crate:fleet-tracking').map((line) => line.strength))).toEqual(new Set([0.8]));
});

test('the change of a folder with many lines shows only the new and the removed ones', async ({ page }) => {
  await open(page, pages().fleet, `view=change&${FOLDER}`);
  await expect(page.locator('#note .help')).toHaveText(HELP);
  const marked = await page.locator('#map .line.m-new, #map .line.m-removed').count();
  expect((await shown(page)).length).toBe(marked);
  const affected = page.locator('#map .box.m-affected');
  if (await affected.count() > 0) {
    const [fill, wash] = await affected.first().evaluate((node) => [getComputedStyle(node.querySelector('.shape')).fill, getComputedStyle(document.querySelector('#map .box.m-changed .shape, #map .box.m-new .shape')).fill]);
    expect(fill).not.toBe(wash);
  }
});
