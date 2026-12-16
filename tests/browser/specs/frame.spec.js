// The map in a frame of a page of the same origin (12b, "The map in a
// frame"; 12f, "The address and the history"): the page around the map
// does not jump to the frame when the map starts or goes home.

const { test, expect } = require('@playwright/test');
const { pages } = require('../support/page');
const { openFramed, outerScroll } = require('../support/frame');

// The outer page comes from a route; each other request is aborted.
test.use({ offline: false });

test('the page around a framed map does not scroll to the frame when the map starts', async ({ page }) => {
  const frame = await openFramed(page, pages().shop);
  await page.waitForTimeout(300);
  expect(await outerScroll(page)).toBe(0);
  // Home in a frame is the address without `#`.
  expect(await frame.locator('body').evaluate(() => window.location.href.includes('#'))).toBe(false);
});

test('the page around a framed map does not scroll when the map goes to a level and home again', async ({ page }) => {
  const frame = await openFramed(page, pages().shop);
  const body = frame.locator('body');
  // A click of the mouse (`detail` 1) on the button of the box opens the
  // level (a change of `location.hash`
  // by the test would itself be a navigation that scrolls to the frame).
  await body.evaluate(() => document.querySelector('#map .box[data-part="crate:shop-api"] .inside').dispatchEvent(new MouseEvent('click', { bubbles: true, detail: 1 })));
  await expect(frame.locator('#map .box.open-part')).toHaveAttribute('data-part', 'crate:shop-api');
  await body.evaluate(() => document.getElementById('home').click());
  await expect(frame.locator('#map .box.open-part')).toHaveCount(0);
  expect(await body.evaluate(() => window.location.href.includes('#'))).toBe(false);
  expect(await outerScroll(page)).toBe(0);
});
