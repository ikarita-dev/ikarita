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

// A tap as a finger gives it. A tap that opens nothing prints the last events:
// they say whether the browser gave no click or the page lost it.
async function tap(page, browserName, x, y) {
  if (browserName !== 'chromium') return page.touchscreen.tap(x, y);
  const session = await page.context().newCDPSession(page);
  const send = (type, touchPoints) => session.send('Input.dispatchTouchEvent', { type, touchPoints });
  await send('touchStart', [{ x, y }]);
  return send('touchEnd', []);
}

// Chromium on Linux gives no click for a tap about 30 ms after a move (the
// measure below). A person needs more time than that between the two.
const AFTER_A_MOVE = 250;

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
  await page.waitForTimeout(AFTER_A_MOVE);
  const at = await rect(page, shape(ROUTES));
  await tap(page, browserName, at.left + 40, at.top + 20);
  await expect(page.locator('.card-label')).toHaveText('routes.rb');
});

// A gesture of the browser itself would give `pointercancel`.
test('each tap soon after a move of the map opens a card, 20 times', async ({ page, browserName }) => {
  const starts = [shape(ROUTES), '#map .more-row', null];
  for (let round = 1; round <= 20; round += 1) {
    await bring(page, shape(ROUTES), 195, 330);
    const start = starts[round % 3];
    const at = start ? await rect(page, start) : { left: 40, right: 60, top: 640, bottom: 660 };
    const [x, y] = [(at.left + at.right) / 2, (at.top + at.bottom) / 2];
    const before = await rect(page, shape(ROUTES));
    await fingers(page, browserName, [[x, y, x + 20, y - 30]]);
    await expect.poll(async () => Math.round((await rect(page, shape(ROUTES))).left - before.left), `move ${round}`).toBe(20);
    await page.waitForTimeout(AFTER_A_MOVE);
    await tap(page, browserName, before.left + 60, before.top - 10);
    await expect(page.locator('.card-label'), `tap ${round}`).toHaveText('routes.rb');
    const close = await rect(page, '.card-buttons > :last-child');
    await tap(page, browserName, (close.left + close.right) / 2, (close.top + close.bottom) / 2);
    await expect(card(page), `close ${round}`).toBeHidden();
  }
  expect(await page.evaluate(() => window.heard.filter((line) => /^(pointercancel|contextmenu) /.test(line) && !line.includes('by a script')))).toEqual([]);
});

// A measure: after which gap does Chromium give a click for a tap that follows a
// move? It prints one line on each machine, and gives the lost taps that a real
// finger can make: 200 ms or more after a move, or a second time.
async function measure(page, browserName, name) {
  const session = await page.context().newCDPSession(page);
  const sent = [];
  const send = (type, x, y) => sent.push(session.send('Input.dispatchTouchEvent', { type, touchPoints: type === 'touchEnd' ? [] : [{ x, y }] }));
  const wait = (time) => new Promise((done) => { setTimeout(done, time); });
  const moves = {
    slow: { x: 20, y: -30, steps: 8, pause: 30 },
    fast: { x: 0, y: -300, steps: 6, pause: 10 },
  };
  const [lines, lost] = [[], []];
  for (const [speed, move] of Object.entries(moves)) {
    const results = [];
    for (const gap of [20, 50, 100, 150, 200, 300, 600]) {
      await bring(page, shape(ROUTES), 195, 600);
      const at = await rect(page, shape(ROUTES));
      const [x, y] = [at.left + 40 + move.x, at.top + 20 + move.y];
      await page.evaluate(() => { window.heard = []; });
      // Nothing waits for an answer of the browser: the finger keeps its speed.
      send('touchStart', 320, 700);
      for (let step = 1; step <= move.steps; step += 1) {
        await wait(move.pause);
        send('touchMove', 320 + (move.x * step) / move.steps, 700 + (move.y * step) / move.steps);
      }
      send('touchEnd');
      await wait(gap);
      for (const pause of [300, 500]) {
        send('touchStart', x, y);
        send('touchEnd');
        await wait(pause);
      }
      await Promise.all(sent.splice(0));
      const heard = (await page.evaluate(() => window.heard)).filter((line) => !line.includes('by a script')).map((line) => line.split(' '));
      const [start, first, second] = heard.filter(([type]) => type === 'pointerdown').map(([, time]) => Number(time));
      const end = Number(heard.find(([type]) => type === 'pointerup')[1]);
      const clicks = heard.filter(([type]) => type === 'click').map(([, time]) => Number(time));
      const [one, two] = [clicks.some((time) => time >= first && time < second), clicks.some((time) => time >= second)];
      const result = `${first - end} ms ${one ? 'yes' : `NO, then ${two ? 'yes' : 'NO'} after ${second - first} ms`}`;
      results.push(`${gap}: ${result}`);
      if (!one && (first - end >= 200 || !two)) lost.push(`${speed}, ${result}`);
      move.time = end - start;
      // The next measure starts with no card.
      await wait(300);
      await tap(page, browserName, 20, 200);
      await expect(card(page)).toBeHidden();
    }
    lines.push(`${speed} move of ${Math.round(Math.hypot(move.x, move.y))} px in ${move.time} ms [${results.join('; ')}]`);
  }
  console.log(`A click for a tap after a move, ${name}, ${browserName} on ${process.platform}: ${lines.join(' ')}`);
  return lost;
}

test('Chromium gives a click for a tap 200 ms after a move', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'only Chromium has a real finger that moves');
  expect(await measure(page, browserName, 'the page')).toEqual([]);
});

// The reason that this works on Linux, checked on each machine: the browser keeps
// no move of 8 px or more. It does not tell the page about each smaller one.
test('the page takes the moves of a finger from the browser', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'only Chromium has a real finger that moves');
  await page.evaluate(() => {
    window.moves = [];
    window.addEventListener('touchmove', ({ touches, cancelable, defaultPrevented }) => window.moves.push([touches[0].clientX, cancelable, defaultPrevented]), { passive: true });
  });
  await fingers(page, browserName, [[50, 650, 90, 650]]);
  await expect.poll(() => page.evaluate(() => window.moves.at(-1))).toEqual([90, true, true]);
  const kept = await page.evaluate(() => window.moves.filter(([x, , isTaken]) => x >= 58 && !isTaken));
  expect(kept).toEqual([]);
});

// Two other forms of the repair, only to compare them on each machine: this
// test prints, and it does not judge. `the end alone` takes the form of the page
// away.
for (const [name, isAlone] of [['the end alone', true], ['the moves and the end', false]]) {
  test(`a measure of another form: ${name}`, async ({ page, browserName }) => {
    test.skip(browserName !== 'chromium', 'only Chromium has a real finger that moves');
    await page.evaluate((alone) => {
      let [from, moved] = [];
      const hear = (type, act) => window.addEventListener(type, act, { capture: true, passive: false });
      hear('touchstart', ({ touches }) => { [from, moved] = [touches[0], false]; });
      hear('touchmove', (event) => {
        const { clientX, clientY } = event.touches[0];
        if (Math.hypot(clientX - from.clientX, clientY - from.clientY) >= 8) moved = true;
        if (alone) event.stopImmediatePropagation();
      });
      hear('touchend', (event) => { if (moved) event.preventDefault(); });
    }, isAlone);
    await measure(page, browserName, name);
  });
}

// The page takes the moves of a finger only on the map.
test('a finger scrolls the list, the card and the line of facts', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'only Chromium has a real finger that moves');
  const scrolls = async (selector) => {
    const at = await rect(page, selector);
    const top = () => page.evaluate(([x, y]) => {
      let sum = 0;
      for (let node = document.elementFromPoint(x, y); node; node = node.parentElement) sum += node.scrollTop;
      return sum;
    }, [at.left + 60, (at.top + at.bottom) / 2]);
    const y = Math.min(at.bottom, 844) - 8;
    expect(await top(), selector).toBe(0);
    await fingers(page, browserName, [[at.left + 60, y, at.left + 60, y - 150]]);
    await expect.poll(top, selector).toBeGreaterThan(0);
  };
  await openPhone(page, 'docs-rs');
  await ready(page);
  await scrolls('.facts-text');
  await openPhone(page, CAMPFIRE);
  await ready(page);
  await bring(page, shape(ROUTES), 195, 250);
  const at = await rect(page, shape(ROUTES));
  await tap(page, browserName, at.left + 40, at.top + 20);
  await expect(card(page)).toBeVisible();
  await scrolls('.card-body');
  await page.locator('#parts').click();
  await scrolls('#aside');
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
  await fingers(page, browserName, [[at.left + 40, at.top + 20, at.left + 45, at.top + 25]], 4);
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
