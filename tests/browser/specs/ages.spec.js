// The ages of the descriptions in the page of the local server (13b): the
// card shows its text at once and asks for its age, and Share takes all
// ages with it, in Chromium, Firefox and WebKit.

const { test, expect } = require('@playwright/test');
const { reading } = require('../support/reading');
const { serve, stop } = require('../support/serve');

test.use({ offline: false });

const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'lib/index.js': '/**\n * @file Starts the shop.\n */\nimport { cart } from "./cart.js";\nconsole.log(cart);\n',
  'lib/cart.js': '/**\n * @file The cart of a user.\n */\nexport const cart = () => 1;\n',
};
const AGE = /^Description last changed on \d{4}-\d{2}-\d{2} \(commit [0-9a-f]{7}\)\. No commit changed this part after that\.$/;
const WAITS = 'Asking git when this description last changed…';

const card = (page) => page.locator('.card');
const age = (page) => page.locator('.card .age');
const at = (url, file) => `${url}#sel=js-file:lib/${file}`;

// Holds each answer to a path until the test lets it go.
async function hold(page, path) {
  let go;
  const wait = new Promise((resolve) => { go = resolve; });
  const asked = [];
  await page.route(path, async (route) => {
    asked.push(new URL(route.request().url()).pathname);
    await wait;
    await route.continue();
  });
  return { go, asked };
}

test('the card shows its text at once, then its age, and asks one time', async ({ page }) => {
  await reading(page, FILES, async ({ server }) => {
    const held = await hold(page, '**/age/**');
    await page.goto(at(server.url, 'cart.js'));
    await expect(card(page)).toContainText('The cart of a user.');
    await expect(age(page)).toHaveText(WAITS);
    const height = (await age(page).boundingBox()).height;
    held.go();
    await expect(age(page)).toHaveText(AGE);
    await expect(age(page)).toHaveAttribute('title', /^[0-9a-f]{40}$/);
    // The rest of the card does not move.
    expect(Math.abs((await age(page).boundingBox()).height - height)).toBeLessThan(1);
    await page.goto(at(server.url, 'index.js'));
    await expect(card(page)).toContainText('Starts the shop.');
    await expect(age(page)).toHaveText(AGE);
    await page.goto(at(server.url, 'cart.js'));
    await expect(card(page)).toContainText('The cart of a user.');
    await expect(age(page)).toHaveText(AGE);
    expect(held.asked).toEqual(['/age/js-file%3Alib%2Fcart.js', '/age/js-file%3Alib%2Findex.js']);
  });
});

test('Share asks for all ages, and the shared map has them', async ({ page, context }) => {
  await page.addInitScript(() => {
    const keep = async (items) => { window.__copied = await (await items[0].getType('text/plain')).text(); };
    Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => ({ write: keep, writeText: async (text) => { window.__copied = text; } }) });
  });
  const { origin } = JSON.parse(process.env.PAGE_TESTS_SERVICE);
  await reading(page, FILES, async ({ repo }) => {
    const server = await serve(repo, ['open', '--service', origin]);
    try {
      const held = await hold(page, '**/ages');
      await page.goto(at(server.url, 'cart.js'));
      await expect(age(page)).toHaveText(AGE);
      const words = await age(page).textContent();
      await page.click('#share');
      await expect(page.locator('#tip')).toContainText('Asking git when each description last changed. A large map can take a minute…');
      held.go();
      await expect(page.locator('#tip strong')).toHaveText('Link copied.');
      const link = await page.evaluate(() => window.__copied);
      const reader = await context.newPage();
      for (const file of ['cart.js', 'index.js']) {
        await reader.goto('about:blank');
        await reader.goto(link.replace(/&sel=[^&]*/, `&sel=js-file:lib/${file}`));
        await expect(age(reader)).toHaveText(words);
      }
      await page.locator('#tip').getByRole('button', { name: 'Delete link' }).click();
      await expect(page.locator('#tip strong')).toHaveText('Link deleted.');
    } finally {
      await stop(server);
    }
  });
});

test('when the server stopped, the card and Share say so', async ({ page }) => {
  await reading(page, FILES, async ({ server }) => {
    await page.goto(at(server.url, 'cart.js'));
    await expect(age(page)).toHaveText(AGE);
    await stop(server);
    await page.goto(at(server.url, 'index.js'));
    await expect(card(page)).toContainText('Starts the shop.');
    await expect(age(page)).toHaveText('The age of the description is not known.');
    await page.click('#share');
    await expect(page.locator('#tip strong')).toHaveText('The map was not shared.');
    await expect(page.locator('#tip')).toContainText('The map server stopped.');
  }, { allow: true });
});
