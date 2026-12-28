// A name of a file or a folder that a card shows is never dead (12e, D1113):
// a click opens its card, its text or its page on GitHub. The five maps of
// the page Examples are of real projects, one for each kind of framework. Here
// they are in a page of this build: the site shows them with a released view.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { serve, stop } = require('../support/serve');
const { reading } = require('../support/reading');
const { EXAMPLES, mapOf, pageOf } = require('../support/examples');
const { pathsOf, deadNames } = require('../support/names');

test.use({ offline: false });

// Some parts of each kind, and each folder with a quiet box.
function chosen(data, most) {
  const kinds = new Map();
  for (const part of data.now.parts) {
    const kind = `${part.name.split(':')[0]} ${part.description ? 'said' : ''}`;
    kinds.set(kind, [...(kinds.get(kind) || []), part.name]);
  }
  const home = data.levels.find((level) => level.open === data.homeOpen);
  const quiet = (home.quiet?.boxes || []).map(([own]) => `dir:${own}`);
  return [...kinds.values()].flatMap((names) => names.filter((_, at) => at % Math.ceil(names.length / most) === 0)).concat(quiet);
}

for (const name of EXAMPLES) {
  test(`no name of a file or a folder is dead in the cards of ${name}`, async ({ page }, info) => {
    test.setTimeout(180_000);
    const data = mapOf(name);
    const paths = pathsOf(data);
    const routes = data.now.parts.flatMap((part) => [...part.entryPoints.filter((item) => item.interface === 'rest'), ...part.pages]).map((item) => item.label);
    const dead = {};
    const shown = new Set();
    const address = pageOf(data, info.outputPath(`${name}.html`));
    let looks = 0;
    const look = async (position) => {
      // WebKit lets a page write its address 100 times in 10 seconds, so a
      // new page comes before that.
      if (looks % 40 === 0) {
        await page.goto('about:blank');
        await page.goto(address);
        await expect(page.locator('#map .box').first()).toBeAttached();
      }
      looks += 1;
      await page.evaluate((text) => new Promise((next) => {
        window.addEventListener('hashchange', () => requestAnimationFrame(() => setTimeout(next)), { once: true });
        window.location.hash = text;
      }), position);
      if (await page.locator('.card').isHidden()) return;
      // Each closed list of the card too.
      await page.evaluate(() => { for (const more of document.querySelectorAll('.card details')) more.open = true; });
      shown.add(position.split(/[=:]/).slice(0, 3).join(' '));
      const found = await page.evaluate(`(${deadNames})(${JSON.stringify(paths)})`);
      if (found.length > 0) dead[position] = found;
    };
    for (const view of ['structure', 'change', 'impact']) {
      for (const part of chosen(data, 4)) await look(`view=${view}&sel=${encodeURIComponent(part)}`);
    }
    for (const label of routes.filter((_, at) => at % Math.ceil(routes.length / 12) === 0)) await look(`follow=${encodeURIComponent(label)}`);
    expect(dead).toEqual({});
    expect(shown.size).toBeGreaterThan(5);
  });
}

const FILES = {
  'package.json': '{ "name": "shop", "main": "lib/index.js" }\n',
  'lib/index.js': 'import { cart } from "./cart.js";\nconsole.log(cart);\n',
  'lib/cart.js': 'export const cart = 1;\n',
  '.github/workflows/check.yml': 'on: push\n',
  'hooks/deep/one/pre-backup': 'echo one\n',
  'hooks/deep/two/last.txt': 'two\n',
  'hooks/post-restore': 'echo done\n',
  'README.md': '# The shop\n',
};
const inside = (page) => page.locator('.card .inside-items');
const title = (page) => page.locator('.read-title');

for (const width of [1440, 390]) {
  test(`with a server, the card of a folder opens its files and its folders, ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 850 });
    await reading(page, FILES, async ({ server }) => {
      await page.goto(`${server.url}#sel=dir:hooks`);
      await page.reload();
      await expect(page.locator('.card-label')).toHaveText('hooks/');
      // The disk has no address, so the head has no button for a folder.
      await expect(page.locator('.card-buttons')).toHaveText('Close');
      const file = inside(page).getByRole('button', { name: 'post-restore' });
      await file.click();
      await expect(title(page)).toHaveText('hooks/post-restore');
      await expect(page.locator('.read-text')).toHaveText('echo done\n', { useInnerText: false });
      await page.keyboard.press('Escape');
      await expect(page.locator('.card-label')).toHaveText('hooks/');
      await expect(file).toBeFocused();
      // The keys, then Back of the browser.
      await page.keyboard.press('Enter');
      await expect(title(page)).toBeVisible();
      await page.goBack();
      await expect(page.locator('.read')).toBeHidden();
      await expect(page.locator('.card-label')).toHaveText('hooks/');
      // A folder with no card shows its files under it.
      const folder = inside(page).locator('summary', { hasText: 'deep/' });
      await folder.focus();
      await page.keyboard.press('Enter');
      await inside(page).locator('summary', { hasText: 'two/' }).click();
      await inside(page).getByRole('button', { name: 'last.txt' }).click();
      await expect(title(page)).toHaveText('hooks/deep/two/last.txt');
      await page.keyboard.press('Escape');
      await expect(inside(page).getByRole('button', { name: 'last.txt' })).toBeFocused();
      // Nothing goes out of the card.
      expect(await page.locator('.card-body').evaluate((body) => body.scrollWidth - body.clientWidth)).toBe(0);
    });
  });

  test(`in the map of once-campfire, the card of hooks/ opens its files on GitHub, ${width} px`, async ({ page, context }, info) => {
    await context.route('https://github.com/**', (route) => route.fulfill({ contentType: 'text/html', body: '<p>GitHub</p>' }));
    await page.setViewportSize({ width, height: 850 });
    const data = mapOf('once-campfire');
    const base = 'https://github.com/basecamp/once-campfire';
    const address = pageOf(data, info.outputPath('once-campfire.html'));
    await page.goto(`${address}#sel=dir:hooks`);
    const opens = async (link, address) => {
      const [tab] = await Promise.all([context.waitForEvent('page'), link.click()]);
      await tab.waitForURL(address);
      expect(await tab.evaluate(() => window.opener)).toBeNull();
      await tab.close();
    };
    const link = inside(page).getByRole('link', { name: 'pre-backup Opens on GitHub in a new tab' });
    await expect(link.locator('.out')).toBeVisible();
    // The name is on one line: the words at its right take what is left.
    expect(await link.locator('.row-name').evaluate((name) => name.getClientRects().length)).toBe(1);
    expect(await link.locator('.row-name').evaluate((name) => name.offsetHeight / parseFloat(getComputedStyle(name).fontSize))).toBeLessThan(2);
    await opens(link, `${base}/blob/${data.commit.id}/hooks/pre-backup`);
    await opens(page.locator('.card-buttons').getByRole('link', { name: 'Open the folder on GitHub' }), `${base}/tree/${data.commit.id}/hooks/`);
    await expect(page.locator('.card-label')).toHaveText('hooks/');
    // The words of a row show only when they are not the reason of the folder
    // that holds it, at each depth.
    await expect(inside(page).locator('.item-text')).toHaveCount(0);
    await page.goto(`${address}#sel=dir:.github`);
    await expect(page.locator('.card-label')).toHaveText('.github/');
    for (const folder of await inside(page).locator('summary').all()) await folder.click();
    const row = (text) => inside(page).locator('li').filter({ hasText: text }).last();
    await expect(row('dependabot.yml').locator('.item-text')).toHaveText('settings');
    await expect(row('publish-image.yml').locator('.item-text')).toHaveCount(0);
    await expect(row('preapproved.md').locator('.item-text')).toHaveCount(0);
    // The arrow of each open folder points down, when its movement ends.
    for (const arrow of await inside(page).locator('summary .chev').all()) await expect(arrow).toHaveCSS('transform', 'matrix(0, 1, -1, 0, 0, 0)');
    // A folder inside opens in the same list.
    await page.goto(`${address}#sel=dir:docs`);
    await expect(page.locator('.card-label')).toHaveText('docs/');
    await expect(inside(page).locator('li').first()).toBeVisible();
    expect(await page.evaluate(`(${deadNames})(${JSON.stringify(['docs/'])})`)).toEqual([]);
  });
}

test('with a server, the names in the card of a change open too', async ({ page }) => {
  await reading(page, FILES, async ({ repo, server }) => {
    void server;
    fs.writeFileSync(path.join(repo.root, 'lib/cart.js'), 'export const cart = 2;\n');
    fs.writeFileSync(path.join(repo.root, 'hooks/post-restore'), 'echo changed\n');
    repo.git(['commit', '-qam', 'Change the cart']);
    const next = await serve(repo, ['open', '--since', 'HEAD~1']);
    try {
      await page.goto(`${next.url}#view=change`);
      await page.reload();
      await page.locator('.why-row').first().click();
      await expect(page.locator('.why-file').first()).toBeAttached();
      await page.evaluate(() => { for (const more of document.querySelectorAll('.card details')) more.open = true; });
      const paths = Object.keys(FILES);
      expect(await page.evaluate(`(${deadNames})(${JSON.stringify(paths)})`)).toEqual([]);
      const file = page.locator('.why-file').getByRole('button', { name: 'lib/cart.js' });
      await file.click();
      await expect(title(page)).toHaveText('lib/cart.js');
      await page.keyboard.press('Escape');
      await expect(file).toBeFocused();
    } finally {
      await stop(next);
    }
  });
});
