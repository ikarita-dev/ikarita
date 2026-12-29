// The fingers on the map of a narrow screen (12h, "The fingers on the map"):
// one finger moves the picture from each place, two fingers zoom, and a tap
// takes the nearest target.

const { test, expect } = require('../support/test');
const { openPhone, ready, rect, bring, boxOf } = require('../support/phone');

test.use({ offline: false, viewport: { width: 390, height: 844 }, hasTouch: true });

const CAMPFIRE = 'once-campfire';
const ROUTES = 'route-file:config/routes.rb';
const card = (page) => page.locator('#stage > .card');
const shape = (part) => `${boxOf(part)} .shape`;
const percent = async (page) => Number((await page.locator('#percent').textContent()).slice(0, -1));

// Moves fingers on the screen, each [from x, from y, to x, to y]: the real
// touch of Chromium, and in the other browsers, where Playwright has only a
// tap, the events that a finger gives.
async function fingers(page, browserName, moves, steps = 8) {
  const at = (step) => moves.map(([x, y, toX, toY], id) => ({ id, x: x + ((toX - x) * step) / steps, y: y + ((toY - y) * step) / steps }));
  if (browserName === 'chromium') {
    const session = await page.context().newCDPSession(page);
    const send = (type, touchPoints) => session.send('Input.dispatchTouchEvent', { type, touchPoints });
    await send('touchStart', at(0));
    for (let step = 1; step <= steps; step += 1) await send('touchMove', at(step));
    await send('touchEnd', []);
    return;
  }
  await page.evaluate((all) => {
    const target = all[0].map(({ x, y }) => document.elementFromPoint(x, y));
    const send = (type, points) => points.forEach(({ id, x, y }) => target[id].dispatchEvent(new PointerEvent(type, {
      pointerId: 40 + id, pointerType: 'touch', isPrimary: id === 0, button: type === 'pointermove' ? -1 : 0,
      buttons: type === 'pointerup' ? 0 : 1, clientX: x, clientY: y, bubbles: true, cancelable: true,
    })));
    send('pointerdown', all[0]);
    for (const points of all.slice(1)) send('pointermove', points);
    send('pointerup', all.at(-1));
  }, Array.from({ length: steps + 1 }, (_, step) => at(step)));
}

// A tap as a finger gives it: down, up, and the click of the browser. It waits
// for each event and not for a time. A tap that opens nothing says whether the
// browser gave no click or the page lost it, with the last events.
async function tap(page, browserName, x, y) {
  const count = (type) => page.evaluate((name) => window.heard.filter((line) => line.startsWith(`${name} `)).length, type);
  const wait = async (type, act) => {
    const before = await count(type);
    await act();
    await expect.poll(() => count(type), `the browser gives ${type}`).toBeGreaterThan(before);
  };
  await wait('click', async () => {
    if (browserName !== 'chromium') return page.touchscreen.tap(x, y);
    const session = await page.context().newCDPSession(page);
    const send = (type, touchPoints) => session.send('Input.dispatchTouchEvent', { type, touchPoints });
    await wait('pointerdown', () => send('touchStart', [{ x, y }]));
    return wait('pointerup', () => send('touchEnd', []));
  });
}

test.afterEach(async ({ page }, info) => {
  if (info.status !== info.expectedStatus) console.log(`The last events of "${info.title}":\n${(await page.evaluate(() => window.heard)).slice(-40).join('\n')}`);
});

test.beforeEach(async ({ page }) => {
  await page.addInitScript(() => {
    window.heard = [];
    const at = (node) => node.closest?.('.box')?.dataset.part || node.id || node.nodeName || 'window';
    for (const type of ['pointerdown', 'pointermove', 'pointerup', 'pointercancel', 'click', 'contextmenu', 'resize']) {
      window.addEventListener(type, ({ timeStamp, isTrusted, isPrimary, pointerId, clientX, clientY, detail, target }) => {
        window.heard.push([type, Math.round(timeStamp), isTrusted ? '' : 'by a script', `finger ${pointerId}${isPrimary ? '' : ' not first'}`, Math.round(clientX), Math.round(clientY), `detail ${detail}`, at(target)].join(' '));
      }, true);
    }
  });
  await openPhone(page, CAMPFIRE);
  await ready(page);
  // The start shows only the end of this box (D1120): each finger needs all of it.
  await bring(page, shape(ROUTES), 195, 330);
});

test('one finger moves the picture from a box, a row and the empty map, and it selects nothing', async ({ page, browserName }) => {
  const from = {
    box: await rect(page, shape(ROUTES)),
    row: await rect(page, '#map .more-row'),
    map: { left: 40, right: 60, top: 640, bottom: 660 },
  };
  for (const [name, at] of Object.entries(from)) {
    const [x, y] = [(at.left + at.right) / 2, (at.top + at.bottom) / 2];
    const before = await rect(page, shape(ROUTES));
    // The page can hear the last move after the answer of the browser.
    const moved = () => expect.poll(async () => {
      const now = await rect(page, shape(ROUTES));
      return [now.left - before.left, now.top - before.top].map(Math.round).join();
    }, name);
    await fingers(page, browserName, [[x, y, x + 50, y + 70]]);
    await moved().toBe('50,70');
    await fingers(page, browserName, [[x, y, x - 50, y - 70]]);
    await moved().toBe('0,0');
    await expect(card(page), name).toBeHidden();
  }
  // A tap after a move is a tap.
  const at = await rect(page, shape(ROUTES));
  await tap(page, browserName, at.left + 40, at.top + 20);
  await expect(page.locator('.card-label')).toHaveText('routes.rb');
});

// A real finger taps directly after it moved the map, when the browser can
// still hold its own gesture. A gesture of the browser gives `pointercancel`.
test('each tap directly after a move of the map opens a card, 20 times', async ({ page, browserName }) => {
  const starts = [shape(ROUTES), '#map .more-row', null];
  for (let round = 1; round <= 20; round += 1) {
    await bring(page, shape(ROUTES), 195, 330);
    const start = starts[round % 3];
    const at = start ? await rect(page, start) : { left: 40, right: 60, top: 640, bottom: 660 };
    const [x, y] = [(at.left + at.right) / 2, (at.top + at.bottom) / 2];
    const before = await rect(page, shape(ROUTES));
    await fingers(page, browserName, [[x, y, x + 20, y - 30]]);
    await expect.poll(async () => Math.round((await rect(page, shape(ROUTES))).left - before.left), `move ${round}`).toBe(20);
    await tap(page, browserName, before.left + 60, before.top - 10);
    await expect(page.locator('.card-label'), `tap ${round}`).toHaveText('routes.rb');
    const close = await rect(page, '.card-buttons > :last-child');
    await tap(page, browserName, (close.left + close.right) / 2, (close.top + close.bottom) / 2);
    await expect(card(page), `close ${round}`).toBeHidden();
  }
  expect(await page.evaluate(() => window.heard.filter((line) => /^(pointercancel|contextmenu) /.test(line) && !line.includes('by a script')))).toEqual([]);
});

// A tablet that turns under a finger: the page of a computer hears the end of
// this finger, and the layout of a phone does not.
test('a tap opens a card after a finger whose end was not heard', async ({ page, browserName }) => {
  const send = (type) => page.evaluate((name) => {
    document.querySelector('#map').dispatchEvent(new PointerEvent(name, { pointerId: 77, pointerType: 'touch', isPrimary: true, clientX: 40, clientY: 640, bubbles: true }));
  }, type);
  await send('pointerdown');
  await page.setViewportSize({ width: 1200, height: 844 });
  await expect(page.locator('#ground')).toBeVisible();
  await send('pointerup');
  await page.setViewportSize({ width: 390, height: 844 });
  await expect(page.locator('#ground')).toBeHidden();
  await bring(page, shape(ROUTES), 195, 330);
  const at = await rect(page, shape(ROUTES));
  await tap(page, browserName, at.left + 40, at.top + 20);
  await expect(page.locator('.card-label')).toHaveText('routes.rb');
});

test('a finger that moves some px on a box is a tap', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'only a real finger makes a click');
  const at = await rect(page, shape(ROUTES));
  await fingers(page, browserName, [[at.left + 40, at.top + 20, at.left + 44, at.top + 22]], 2);
  await expect(page.locator('.card-label')).toHaveText('routes.rb');
  expect((await rect(page, shape(ROUTES))).left).toBe(at.left);
});

test('two fingers zoom around the point between them, and the page keeps its size', async ({ page, browserName }) => {
  const at = await rect(page, shape(ROUTES));
  const [x, y] = [at.left + 60, at.top + 40];
  const before = await percent(page);
  // The point of the box that is between the fingers stays there.
  await fingers(page, browserName, [[x - 30, y, x - 60, y], [x + 30, y, x + 60, y]], 12);
  expect(await percent(page)).toBe(before * 2);
  const large = await rect(page, shape(ROUTES));
  expect(Math.abs(large.left + 120 - x)).toBeLessThan(1.5);
  expect(Math.abs(large.top + 80 - y)).toBeLessThan(1.5);
  await fingers(page, browserName, [[x - 60, y, x - 30, y], [x + 60, y, x + 30, y]], 12);
  expect(await percent(page)).toBe(before);
  // The two fingers together move it.
  await fingers(page, browserName, [[x - 30, y, x + 10, y + 50], [x + 30, y, x + 70, y + 50]]);
  const moved = await rect(page, shape(ROUTES));
  expect(Math.abs(moved.left - at.left - 40)).toBeLessThan(1.5);
  expect(Math.abs(moved.top - at.top - 50)).toBeLessThan(1.5);
  expect(await page.evaluate(() => window.visualViewport.scale)).toBe(1);
  await page.waitForTimeout(50);
  await expect(card(page)).toBeHidden();
});

test('a mouse in a narrow window works as on a computer', async ({ page }) => {
  const before = await rect(page, shape(ROUTES));
  await page.mouse.move(40, 640);
  await page.mouse.down();
  await page.mouse.move(90, 700, { steps: 4 });
  await page.mouse.up();
  expect(Math.abs((await rect(page, shape(ROUTES))).left - before.left - 50)).toBeLessThan(1);
  await page.locator(shape(ROUTES)).click();
  await expect(card(page)).toBeVisible();
  await page.mouse.click(20, 330);
  await expect(card(page)).toBeHidden();
});

test('a tap takes the nearest target within 22 px, and farther away it closes the panel', async ({ page }) => {
  const at = await rect(page, shape(ROUTES));
  await page.touchscreen.tap(at.left + 60, at.top - 20);
  await expect(page.locator('.card-label')).toHaveText('routes.rb');
  await page.touchscreen.tap(at.left - 50, at.top + 20);
  await expect(card(page)).toBeHidden();
  // A row of 14 px: 12 px under it.
  const rows = await page.locator('#map .frame-row').count();
  const more = await rect(page, '#map .more-row');
  await page.touchscreen.tap(more.left + 20, more.bottom + 12);
  await expect.poll(async () => await page.locator('#map .frame-row').count() !== rows || await card(page).isVisible() || page.url().includes('open=')).toBe(true);
});
