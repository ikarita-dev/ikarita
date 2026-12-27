// The wheel over the card (12b, "The size and the move"; 12e; D332,
// issue 13): over the small card and the large card, the wheel scrolls
// the content of the card, and the picture of the map does not move; the
// map takes the wheel only when the pointer is over the map. In the top
// window and in a frame.

const { test, expect } = require('../support/test');
const { pages, snapshot, watch, open, selectBox } = require('../support/page');
const { openFramed, outerScroll } = require('../support/frame');

// The outer page of a frame comes from a route; each other request is aborted.
test.use({ offline: false });

const appOf = (file) => snapshot(file).now.parts.find((part) => part.parent === null && part.role === 'app').name;

// Turns the wheel over the content of the card (the locator `scope` is the
// page or the frame), and checks that the card scrolls and the map stays.
async function wheelOverCard(page, scope) {
  const body = scope.locator('.card-body');
  expect(await body.evaluate((node) => node.scrollHeight > node.clientHeight + 100)).toBe(true);
  const before = await scope.locator('#map').getAttribute('viewBox');
  const place = await body.boundingBox();
  await page.mouse.move(place.x + place.width / 2, place.y + place.height / 2);
  await page.mouse.wheel(0, 300);
  await expect.poll(() => body.evaluate((node) => node.scrollTop)).toBeGreaterThan(0);
  expect(await scope.locator('#map').getAttribute('viewBox')).toBe(before);
}

test('in the top window the wheel over a long card scrolls the card, not the map; over the map it moves the map', async ({ page }) => {
  const file = pages().nextLarge;
  const watched = await watch(page, file);
  await open(page, file, '');
  await selectBox(page, appOf(file));
  await wheelOverCard(page, page);
  // Over the map, the wheel moves the picture.
  const before = await page.locator('#map').getAttribute('viewBox');
  const stage = await page.locator('#stage').boundingBox();
  await page.mouse.move(stage.x + 40, stage.y + stage.height / 2);
  await page.mouse.wheel(0, 200);
  await expect.poll(() => page.locator('#map').getAttribute('viewBox')).not.toBe(before);
  // The large card.
  await page.click('.card-size:not(.card-fold)');
  await expect(page.locator('.card.large')).toBeVisible();
  await page.locator('.card-body').evaluate((node) => { node.scrollTop = 0; });
  await wheelOverCard(page, page);
  expect(await watched.all()).toEqual([]);
});

test('in a frame the wheel over a long card scrolls the card, not the map and not the page around it', async ({ page }) => {
  const file = pages().nextLarge;
  const frame = await openFramed(page, file, 100);
  // A click on the box makes the map active and opens the card.
  const box = await frame.locator(`#map .box[data-part="${appOf(file)}"] .shape`).boundingBox();
  await page.mouse.click(box.x + 20, box.y + 10);
  await expect(frame.locator('.card')).toBeVisible();
  const scroll = await outerScroll(page);
  await wheelOverCard(page, frame);
  expect(await outerScroll(page)).toBe(scroll);
});
