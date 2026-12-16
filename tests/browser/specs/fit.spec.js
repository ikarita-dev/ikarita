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
const boxPlace = (page, part) => page.locator(`#map .box[data-part="${part}"]`).evaluate((node) => node.getAttribute('transform'));

test('the fit of the structure view and the impact view leaves no band for the parts of the change view', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  // A stage that is low and wide: the height of the level sets the scale.
  await page.setViewportSize({ width: 1600, height: 640 });
  await open(page, file, '');
  // The level has a removed part (`example-shop-before`), drawn only in
  // the change view.
  for (const view of ['', 'view=impact']) {
    if (view) await goTo(page, view);
    await page.click('#fit');
    const { below } = await gaps(page);
    expect(below, `the space under the boxes in "${view}"`).toBeLessThan(50);
  }
  const place = await boxPlace(page, 'crate:shop-api');
  // The change view after its own fit shows its removed part too, and the
  // boxes keep their places in the picture.
  await goTo(page, 'view=change');
  await page.click('#fit');
  await expect(page.locator('#map .box[data-part="crate:shop-legacy-export"]')).toHaveCount(1);
  const { below } = await gaps(page);
  expect(below).toBeGreaterThanOrEqual(0);
  expect(below).toBeLessThan(50);
  expect(await boxPlace(page, 'crate:shop-api')).toBe(place);
  expect(await watched.all()).toEqual([]);
});
