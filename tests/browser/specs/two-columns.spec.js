// The helpers in two columns (33c, D1173), and the start of such a picture on
// a phone (12h, D1174).

const { test, expect } = require('../support/test');
const { pages, open, goTo, snapshot } = require('../support/page');
const { openPhone, ready, rect, boxOf } = require('../support/phone');

const note = (number) => `module:clinic::note${String(number).padStart(2, '0')}`;
const WORDS = 'module:clinic::words';
const FIRST = '/src/main.rs';
const card = '.card:not([hidden])';

// The helpers in the order of the rows: the part, the place in the picture,
// and if the page cuts a text of it.
const helpers = (page) => page.locator('#map .box.small').evaluateAll((all) => all.map((box) => {
  const [x, y] = box.getAttribute('transform').match(/[\d.]+/g).map(Number);
  const cut = [...box.querySelectorAll('.label, .item-text')].some((text) => text.scrollWidth > text.clientWidth + 1);
  return { part: box.dataset.part, x, y, cut };
}).sort((a, b) => a.y - b.y || a.x - b.x));

test('the most used helper is at the left, the next one at its right, and a click opens each side', async ({ page }) => {
  await open(page, pages().crowd);
  const all = await helpers(page);
  expect(all.map((item) => item.part)).toEqual([WORDS, ...Array.from({ length: 10 }, (item, at) => note(at))]);
  expect(new Set(all.map((item) => item.x)).size).toBe(2);
  expect(all.every((item, at) => at % 2 === 0 || (item.y === all[at - 1].y && item.x > all[at - 1].x))).toBe(true);
  expect(all.filter((item) => item.cut)).toEqual([]);
  for (const [part, name] of [[note(1), 'note01'], [note(2), 'note02']]) {
    await page.locator(boxOf(part)).click();
    await expect(page.locator(`${card} .card-label`)).toHaveText(name);
    // The line from a left helper goes round the one beside it.
    await expect(page.locator(`#map .line.chosen[data-to="${part}"]`)).toHaveCount(1);
  }
  // `+N more` shows them all, in two columns too.
  await page.locator('#map .more-row').click();
  const more = await helpers(page);
  expect(more.length).toBe(15);
  expect(new Set(more.map((item) => item.x)).size).toBe(2);
});

test('a new and a removed helper have their place in Change, and the others stay', async ({ page }) => {
  await open(page, pages().crowd);
  const before = await helpers(page);
  await goTo(page, 'view=change');
  const after = await helpers(page);
  expect(after.slice(0, 10)).toEqual(before.slice(0, 10));
  expect(after.slice(10).map((item) => item.part)).toEqual([note(20), note(13)]);
  await expect(page.locator(boxOf(note(20)))).toHaveClass(/m-new/);
  await expect(page.locator(boxOf(note(13)))).toHaveClass(/m-removed/);
  await expect(page.locator(boxOf(note(2)))).toHaveClass(/m-changed/);
  await page.locator(boxOf(note(13))).click();
  await expect(page.locator(`${card} .card-label`)).toHaveText('note13');
});

for (const [width, height] of [[320, 568], [360, 740], [390, 844]]) {
  test.describe(`on a phone of ${width} px`, () => {
    test.use({ viewport: { width, height }, hasTouch: true, offline: false });

    test('the start shows the name of the first box and both columns, and a tap keeps the name', async ({ page }) => {
      await openPhone(page, 'crowd', { data: snapshot(pages().crowd) });
      await ready(page);
      const isIn = ({ left, right }) => left >= 0 && right <= width;
      for (const text of [`${boxOf(FIRST)} .label`, `${boxOf(WORDS)} .shape`, `${boxOf(note(0))} .shape`]) expect(isIn(await rect(page, text)), text).toBe(true);
      // At the right end of the box, where the name is not.
      const box = await rect(page, `${boxOf(FIRST)} .shape`);
      expect(box.width).toBeGreaterThan(width * 0.6);
      await page.touchscreen.tap(Math.min(box.right, width) - 20, box.top + 12);
      await expect(page.locator(`${card} .card-label`)).toHaveText('main.rs');
      expect(isIn(await rect(page, `${boxOf(FIRST)} .label`))).toBe(true);
    });

    for (const part of [FIRST, note(8)]) {
      test(`an address with ${part} shows the box above its card`, async ({ page }) => {
        await openPhone(page, 'crowd', { data: snapshot(pages().crowd), hash: `sel=${encodeURIComponent(part)}` });
        await ready(page);
        const [box, panel] = [await rect(page, `${boxOf(part)} .label`), await rect(page, card)];
        expect(box.left).toBeGreaterThanOrEqual(0);
        expect(box.right).toBeLessThanOrEqual(width);
        expect(box.bottom).toBeLessThanOrEqual(panel.top);
      });
    }
  });
}
