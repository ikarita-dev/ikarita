// The map in a frame of a page of the same origin (12b, "The map in a
// frame"; 12f, "The address and the history"): the page around the map
// does not jump to the frame when the map starts or goes home.

const { test, expect } = require('@playwright/test');
const { pages, watch, open } = require('../support/page');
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

// The wheel in a frame (12b, "The map in a frame"; D170).

const viewBox = (frame) => frame.locator('#map').getAttribute('viewBox');
const active = (frame) => frame.locator('#stage').evaluate((node) => node.classList.contains('active'));
// The colour of the border of the active map, or 'none'.
const border = (frame) => frame.locator('#stage').evaluate((node) => {
  const style = getComputedStyle(node, '::after');
  return style.content === 'none' ? 'none' : style.borderTopColor;
});
// Records whether the map prevented each wheel event.
const recordWheel = (frame) => frame.locator('body').evaluate(() => {
  window.__wheels = [];
  window.addEventListener('wheel', (event) => window.__wheels.push(event.defaultPrevented));
});
const wheels = (frame) => frame.locator('body').evaluate(() => window.__wheels);
// The middle of the empty stage of the map, in the outer page.
async function stagePoint(page) {
  const box = await page.locator('#frame').boundingBox();
  return { x: box.x + 300, y: box.y + 560 };
}

test('in a frame the map is first not active: the wheel scrolls the page around it', async ({ page }) => {
  const frame = await openFramed(page, pages().shop, 100);
  await recordWheel(frame);
  const before = await viewBox(frame);
  const point = await stagePoint(page);
  await page.mouse.move(point.x, point.y);
  await page.mouse.wheel(0, 200);
  await expect.poll(() => outerScroll(page)).toBeGreaterThan(0);
  // With Ctrl too (the pinch of a touchpad): nothing in the map.
  await page.keyboard.down('Control');
  await page.mouse.wheel(0, 100);
  await page.keyboard.up('Control');
  expect(await viewBox(frame)).toBe(before);
  expect(await wheels(frame)).not.toContain(true);
  expect(await active(frame)).toBe(false);
  expect(await border(frame)).toBe('none');
});

test('a click in the map makes it active: the wheel moves the picture, a border shows, the click keeps its effect', async ({ page, browserName }) => {
  // In CI, in Firefox on Linux, the wheel did not move the framed map after
  // the click (2 runs of 2). The probable cause is in this file: the page
  // zoom that Ctrl and the wheel of the test before leave behind. It is not
  // confirmed on Linux. The owner accepted the skip for 0.1.0-alpha.3 on
  // 2026-12-16 (docs/issues/06).
  test.skip(browserName === 'firefox' && process.platform === 'linux', 'In CI the wheel did not move a framed map after a click in Firefox on Linux (issue 06)');
  const frame = await openFramed(page, pages().shop, 100);
  const box = await frame.locator('#map .box[data-part="crate:shop-api"]').boundingBox();
  await page.mouse.click(box.x + 40, box.y + 20);
  expect(await active(frame)).toBe(true);
  await expect(frame.locator('#map .box.selected')).toHaveAttribute('data-part', 'crate:shop-api');
  const accent = await frame.locator('body').evaluate(() => {
    const probe = document.createElement('div');
    probe.style.color = 'var(--accent)';
    document.body.appendChild(probe);
    const colour = getComputedStyle(probe).color;
    probe.remove();
    return colour;
  });
  expect(await border(frame)).toBe(accent);
  await recordWheel(frame);
  const before = await viewBox(frame);
  const scroll = await outerScroll(page);
  const point = await stagePoint(page);
  await page.mouse.move(point.x, point.y);
  await page.mouse.wheel(0, 200);
  await expect.poll(() => viewBox(frame)).not.toBe(before);
  expect(await wheels(frame)).toEqual([true]);
  expect(await outerScroll(page)).toBe(scroll);
});

test('the map stops being active at a click outside it, when the frame loses the focus, and with Escape as its last step', async ({ page }) => {
  const frame = await openFramed(page, pages().shop, 100);
  const point = await stagePoint(page);
  // A click in the tree, outside the stage.
  await page.mouse.click(point.x, point.y);
  expect(await active(frame)).toBe(true);
  await frame.locator('#aside .row[data-key="dir:crates"] .name').click();
  expect(await active(frame)).toBe(false);
  // A click in the page around the frame.
  await page.mouse.click(point.x, point.y);
  expect(await active(frame)).toBe(true);
  await page.mouse.click(20, 20);
  await expect.poll(() => active(frame)).toBe(false);
  // Escape: first its other steps (the selection), then the wheel.
  const box = await frame.locator('#map .box[data-part="crate:shop-api"]').boundingBox();
  await page.mouse.click(box.x + 40, box.y + 20);
  expect(await active(frame)).toBe(true);
  await page.keyboard.press('Escape');
  await expect(frame.locator('#map .box.selected')).toHaveCount(0);
  expect(await active(frame)).toBe(true);
  await page.keyboard.press('Escape');
  expect(await active(frame)).toBe(false);
});

test('in the top window the wheel moves the picture at once, with no border', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  const before = await page.locator('#map').getAttribute('viewBox');
  await page.mouse.move(300, 700);
  await page.mouse.wheel(0, 200);
  await expect.poll(() => page.locator('#map').getAttribute('viewBox')).not.toBe(before);
  expect(await page.locator('#stage').evaluate((node) => node.classList.contains('active') || getComputedStyle(node, '::after').content !== 'none')).toBe(false);
  expect(await watched.all()).toEqual([]);
});

// Touch on a map in a frame (12b, "The map in a frame"; D170): a touch
// does not make the map active, a move of one finger does not move the
// picture (the browser scrolls the page around it), and a tap still
// selects. In the top window a move of one finger still moves it.

// A move of one finger of 60 px up on the empty stage, as the pointer
// events of a touch screen.
const touchMove = (target) => target.locator('#map').evaluate((svg) => {
  const box = svg.getBoundingClientRect();
  const x = box.left + 300;
  const y = box.top + Math.min(560, box.height - 60);
  const send = (type, dy) => svg.dispatchEvent(new PointerEvent(type, {
    pointerId: 7, pointerType: 'touch', isPrimary: true, button: type === 'pointermove' ? -1 : 0,
    buttons: type === 'pointerup' ? 0 : 1, clientX: x, clientY: y - dy, bubbles: true, cancelable: true, composed: true,
  }));
  send('pointerdown', 0);
  for (let dy = 10; dy <= 60; dy += 10) send('pointermove', dy);
  send('pointerup', 60);
});

test.describe('touch', () => {
  test.use({ hasTouch: true });

  test('in a frame a touch does not make the map active, a move of one finger does not move the picture, and a tap selects', async ({ page }) => {
    const frame = await openFramed(page, pages().shop, 100);
    const before = await viewBox(frame);
    await touchMove(frame);
    expect(await viewBox(frame)).toBe(before);
    expect(await active(frame)).toBe(false);
    await frame.locator('#map .box[data-part="crate:shop-cli"] .shape').tap({ position: { x: 40, y: 20 } });
    await expect(frame.locator('#map .box.selected')).toHaveAttribute('data-part', 'crate:shop-cli');
    expect(await active(frame)).toBe(false);
    expect(await border(frame)).toBe('none');
  });

  test('in the top window a move of one finger moves the picture', async ({ page }) => {
    const file = pages().shop;
    const watched = await watch(page, file);
    await open(page, file, '');
    const before = await page.locator('#map').getAttribute('viewBox');
    await touchMove(page);
    expect(await page.locator('#map').getAttribute('viewBox')).not.toBe(before);
    expect(await watched.all()).toEqual([]);
  });
});
