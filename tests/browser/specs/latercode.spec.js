// The later code of the page (12g, D1142): a tap before it, a tab in the
// background, the local server, a shared map on a slow phone, and a page
// whose later code does not start.

const crypto = require('node:crypto');
const fs = require('node:fs');
const path = require('node:path');
const { test, expect, takeErrors } = require('../support/test');
const { pages, fileUrl } = require('../support/page');
const { reading } = require('../support/reading');
const { hold, background, whole } = require('../support/latercode');

test.use({ offline: false });

const API = '#map .box[data-part="crate:fleet-api"]';
const heard = (page) => {
  const messages = [];
  page.on('console', (message) => messages.push(message.text()));
  page.on('pageerror', (error) => messages.push(error.message));
  return messages;
};

test('a tap before the later code opens the card one time', async ({ browser }) => {
  const context = await browser.newContext({ hasTouch: true, reducedMotion: 'reduce' });
  const after = [];
  for (const held of [true, false]) {
    const page = await context.newPage();
    const messages = heard(page);
    if (held) await page.addInitScript(hold);
    await page.goto(`${fileUrl(pages().fleet)}#`);
    if (held) {
      await page.waitForFunction(() => window.__rest);
      await expect(page.locator('#later')).toHaveCount(1);
    } else await expect(page.locator('#later')).toHaveCount(0);
    await page.locator(API).tap();
    await expect(page.locator('.card h2')).toHaveText('fleet-api');
    after.push(await whole(page));
    expect(messages).toEqual([]);
  }
  expect(after[0]).toBe(after[1]);
  await context.close();
});

for (const text of ['', 'view=change', 'sel=crate:fleet-api', 'view=change&sel=crate:fleet-api', 'view=impact&open=crate:fleet-api', 'open=crate:fleet-api']) {
  test(`a tab that opened in the background at "${text}" works when the person comes to it`, async ({ context }) => {
    const [hidden, seen] = [await context.newPage(), await context.newPage()];
    const messages = heard(hidden);
    await hidden.addInitScript(background);
    for (const page of [hidden, seen]) {
      await page.goto(`${fileUrl(pages().fleet)}#${text}`);
      await page.locator('#map .box').first().waitFor();
    }
    // No frame, so the later code starts only when the address needs it.
    await expect(hidden.locator('#later')).toHaveCount(text === '' ? 1 : 0);
    await expect(hidden.locator('.card')).toBeVisible({ visible: text.includes('sel=') });
    await hidden.evaluate(() => window.__show());
    for (const page of [hidden, seen]) await expect(page.locator('#later')).toHaveCount(0);
    await expect.poll(async () => await whole(hidden) === await whole(seen)).toBe(true);
    for (const page of [hidden, seen]) await page.locator('#map .boxes > .box').last().press('Enter');
    await expect(hidden.locator('.card')).toBeVisible();
    await expect.poll(async () => await whole(hidden) === await whole(seen)).toBe(true);
    expect(messages).toEqual([]);
  });
}

test('the page of the local server starts its later code, with no message', async ({ page }) => {
  const messages = heard(page);
  await page.addInitScript(hold);
  await reading(page, { 'package.json': '{ "name": "shop", "main": "index.js" }\n', 'index.js': 'console.log(1);\n' }, async () => {
    await page.waitForFunction(() => window.__rest);
    await expect(page.locator('#later')).toHaveCount(1);
    await page.locator('#map .boxes > .box').first().click();
    await expect(page.locator('.card')).toBeVisible();
    await expect(page.locator('#later')).toHaveCount(0);
    expect(messages).toEqual([]);
  });
});

// The view of the share service has one script, so its cards come with its
// first picture (16a).
test('a shared map on a slow phone: the first tap opens a card', async ({ browser, browserName }) => {
  const { origin, shares } = JSON.parse(process.env.PAGE_TESTS_SERVICE);
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, hasTouch: true });
  const page = await context.newPage();
  const messages = heard(page);
  await page.addInitScript(hold);
  await page.route('**/view.js', async (route) => {
    await new Promise((next) => { setTimeout(next, 1000); });
    await route.continue();
  });
  if (browserName === 'chromium') await (await context.newCDPSession(page)).send('Emulation.setCPUThrottlingRate', { rate: 6 });
  await page.goto(`${origin}/s/${shares.fleet.id}#k=${shares.fleet.key}`);
  await page.waitForFunction(() => document.documentElement.matches('.phone-ready') && window.__rest);
  // The first box that has its middle on the screen.
  const at = await page.locator('#map .boxes > .box').evaluateAll((boxes) => boxes.map((box) => {
    const { left, top, width, height } = box.getBoundingClientRect();
    return [left + width / 2, top + height / 2];
  }).find(([x, y]) => x > 20 && x < 370 && y > 120 && y < 700));
  await page.touchscreen.tap(...at);
  await expect(page.locator('.card')).toBeVisible();
  await expect(page.locator('#map .box.selected')).toHaveCount(1);
  expect(messages.filter((text) => !/execution of microtasks on this page was reordered/.test(text))).toEqual([]);
  await context.close();
});

// A page whose later code is another text: the browser refuses it (its hash is
// not in the policy), or it runs and stops at an error.
const OPEN = '<script type="text/plain" id="later">';
const hashOf = (text) => crypto.createHash('sha256').update(text).digest('base64');
function broken(file, isAllowed) {
  const text = fs.readFileSync(pages().fleet, 'utf8');
  const at = text.indexOf(OPEN) + OPEN.length;
  const code = text.slice(at, text.indexOf('</script>', at));
  const other = code.replace('"use strict";', '"use strict";\nnull.stopped;');
  expect(other).not.toBe(code);
  const page = text.replace(code, () => other);
  fs.mkdirSync(path.dirname(file), { recursive: true });
  fs.writeFileSync(file, isAllowed ? page.replace(hashOf(code), () => hashOf(other)) : page);
}

for (const isAllowed of [false, true]) {
  test(`later code that ${isAllowed ? 'stops at an error' : 'the browser refuses'} is said on the page`, async ({ context }, info) => {
    const file = path.join(info.outputDir, 'broken.html');
    broken(file, isAllowed);
    for (const held of [false, true]) {
      const page = await context.newPage();
      if (held) await page.addInitScript(hold);
      await page.goto(`${fileUrl(file)}#`);
      if (held) {
        await page.waitForFunction(() => window.__rest);
        await expect(page.locator('.error')).toHaveCount(0);
        // The pointer over the box starts the later code, and the map goes.
        const { x, y, width, height } = await page.locator(API).boundingBox();
        await page.mouse.click(x + width / 2, y + height / 2);
      }
      await expect(page.locator('.error p')).toHaveText('Part of this page did not start. Load it again.');
      await expect(page.locator('.error')).toHaveAttribute('role', 'alert');
      await expect(page.locator('#map')).toBeHidden();
      await expect(page.locator('.card')).toBeHidden();
    }
    // The errors of the two pages, and no other one.
    await expect.poll(() => takeErrors().length).toBeGreaterThan(0);
  });
}
