// How a file opens (34a, 12e): from a place in the card and from the list
// Parts, on the page of the local server, on a page in a file and on a
// shared page, with and without an address on GitHub.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { NAME } = require('../support/repo');
const { reading } = require('../support/reading');
const { serve, stop } = require('../support/serve');
const { pages, snapshot, fileUrl } = require('../support/page');

test.use({ offline: false });

const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'lib/index.js': '// Starts the shop.\nimport { cart } from "./cart.js";\nimport { key } from "./secrets.js";\n\nconsole.log(cart, key);\n// ' + 'A long line. '.repeat(60) + '\n',
  'lib/cart.js': `export const cart = () => 1;\n${'// a line\n'.repeat(200)}`,
  'lib/secrets.js': 'export const key = 1;\n',
  'README.md': '# The shop\n',
};
const ORIGIN = 'git@github.com:example-org/shop.git';
const START = '#sel=js-file:lib/cart.js';

const row = (page, key) => page.locator(`.tree [data-key="${key}"]`);
const reader = (page) => page.locator('.read');
const title = (page) => page.locator('.read-title');
const label = (page) => page.locator('.card-label');
const user = (page) => page.locator('.card .used-by .place');
const github = (page) => page.locator('.read-head').getByRole('link', { name: /GitHub/ });

// GitHub is never asked: each address of it gives a small page.
test.beforeEach(({ context }) => context.route('https://github.com/**', (route) => route.fulfill({ contentType: 'text/html', body: '<p>GitHub</p>' })));

// The new tab that `act` opens.
async function tabOf(page, act) {
  const [tab] = await Promise.all([page.context().waitForEvent('page'), act()]);
  await tab.waitForURL(/^https:/, { waitUntil: 'commit' });
  const url = tab.url();
  expect(await tab.evaluate(() => window.opener)).toBeNull();
  await tab.close();
  return url;
}

// The page of the server of a repository whose commit is on GitHub, or not.
const onServer = (page, pushed, run) => reading(page, FILES, async ({ repo, server }) => {
  repo.git(['remote', 'add', 'origin', ORIGIN]);
  if (pushed) repo.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
  await stop(server);
  const next = await serve(repo, ['open']);
  await page.goto(`${next.url}${START}`);
  await page.reload();
  await expect(label(page)).toHaveText('cart.js');
  const base = `https://github.com/example-org/shop/blob/${repo.git(['rev-parse', 'HEAD']).trim()}/`;
  try {
    await run({ repo, base });
  } finally {
    await stop(next);
  }
}, { allow: /.*/ });

for (const width of [1440, 390]) {
  for (const pushed of [true, false]) {
    test(`with a server, a click on a place shows the file at its line, ${pushed ? 'with' : 'with no'} address on GitHub, ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 850 });
      await onServer(page, pushed, async ({ base }) => {
        const place = user(page);
        await expect(place).toHaveText('lib/index.js:2');
        const tabs = page.context().pages().length;
        await place.click();
        await expect(title(page)).toHaveText('lib/index.js');
        await expect(page.locator('.read-numbers b')).toHaveText('2');
        // The complete line has the mark, as wide as the text, also after a
        // scroll to the side; a screen reader hears it.
        await expect(page.getByRole('group', { name: 'lib/index.js, line 2: import { cart } from "./cart.js";' })).toBeFocused();
        for (const left of [0, 400]) {
          const at = await page.locator('.read-body').evaluate((body, x) => {
            body.scrollLeft = x;
            const of = (own) => { const { left: from, right, top, height } = own.getBoundingClientRect(); return { from, right, top, height }; };
            return { body: of(body), room: body.clientWidth, mark: of(body.querySelector('mark')), number: of(body.querySelector('b')), look: getComputedStyle(body.querySelector('mark')).backgroundColor, ground: getComputedStyle(body).backgroundColor };
          }, left);
          expect(at.mark.right).toBeGreaterThanOrEqual(at.body.from + at.room - 1);
          expect(at.number.from).toBeLessThanOrEqual(at.body.from + 1);
          // No gap between the number and the text; the line of the side is 1 px.
          if (left === 0) expect(at.mark.from - at.number.right).toBeLessThanOrEqual(1);
          expect(Math.abs(at.mark.top - at.number.top)).toBeLessThan(1);
          expect(Math.abs(at.mark.height - at.number.height)).toBeLessThan(1);
          expect(at.look).not.toBe(at.ground);
        }
        await expect(page.locator('.read-text')).toHaveText(FILES['lib/index.js'], { useInnerText: false });
        if (pushed) await expect(github(page)).toHaveAttribute('href', `${base}lib/index.js#L2`);
        else await expect(github(page)).toHaveCount(0);
        // The text has the complete width: nothing of the head goes out.
        expect(await page.locator('.read-head').evaluate((head) => head.scrollWidth - head.clientWidth)).toBe(0);
        await page.keyboard.press('Escape');
        await expect(reader(page)).toBeHidden();
        await expect(label(page)).toHaveText('cart.js');
        await expect(place).toBeFocused();
        // The keys, then Back of the browser.
        await page.keyboard.press('Enter');
        await expect(reader(page)).toBeVisible();
        await page.goBack();
        await expect(reader(page)).toBeHidden();
        await expect(label(page)).toHaveText('cart.js');
        expect(page.context().pages()).toHaveLength(tabs);
      });
    });
  }
}

test('with a server, the mark of a line is as wide as the window when the text is not', async ({ page }) => {
  await onServer(page, false, async ({ repo }) => {
    fs.writeFileSync(path.join(repo.root, 'lib/index.js'), '\n\nshort\n');
    await user(page).click();
    const gap = await page.locator('.read-lines').evaluate((box) => {
      const [mark, number] = [...box.querySelectorAll('mark, b')].sort((a, b) => (a.tagName < b.tagName ? 1 : -1)).map((own) => own.getBoundingClientRect());
      const own = box.getBoundingClientRect();
      return { right: own.right - mark.right, between: mark.left - number.right, height: mark.height - number.height };
    });
    // The line is empty: it still has its height.
    expect(gap.right).toBeLessThan(1);
    expect(gap.between).toBeLessThanOrEqual(1);
    expect(Math.abs(gap.height)).toBeLessThan(1);
  });
});

test('with a server, a click with a key or the middle button opens GitHub', async ({ page, browserName }) => {
  await onServer(page, true, async ({ base }) => {
    const key = process.platform === 'darwin' ? 'Meta' : 'Control';
    expect(await tabOf(page, () => user(page).click({ modifiers: [key] }))).toBe(`${base}lib/index.js#L2`);
    // The WebKit of the tests opens no tab with the middle button.
    if (browserName !== 'webkit') expect(await tabOf(page, () => user(page).click({ button: 'middle' }))).toBe(`${base}lib/index.js#L2`);
    await expect(reader(page)).toBeHidden();
    await user(page).click();
    expect(await tabOf(page, () => github(page).click())).toBe(`${base}lib/index.js#L2`);
    // The list opens the text, with no sign of another site.
    await expect(page.locator('.row .out')).toHaveCount(0);
    await page.keyboard.press('Escape');
    // Another file has another address.
    await row(page, '/README.md').click();
    await expect(github(page)).toHaveAttribute('href', `${base}README.md`);
  });
});

test('with a server, a place whose text cannot show says why, and a file in no commit has no address', async ({ page }) => {
  await reading(page, FILES, async ({ repo, server }) => {
    repo.git(['remote', 'add', 'origin', ORIGIN]);
    repo.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
    fs.appendFileSync(path.join(repo.root, 'README.md'), 'More.\n');
    fs.writeFileSync(path.join(repo.root, 'new.txt'), 'new\n');
    await stop(server);
    const next = await serve(repo, ['open']);
    await page.goto(`${next.url}${START}`);
    await page.reload();
    await row(page, '/new.txt').click();
    await expect(title(page)).toHaveText('new.txt');
    await expect(github(page)).toHaveCount(0);
    // The disk has another text: the link says its commit.
    await row(page, '/README.md').click();
    await expect(page.locator('.read-body')).toContainText('More.');
    await expect(github(page)).toHaveAttribute('title', /^The file at commit [0-9a-f]{7}, in a new tab$/);
    await page.keyboard.press('Escape');
    fs.writeFileSync(path.join(repo.root, 'lib/index.js'), Buffer.from([0, 1, 2]));
    await user(page).click();
    await expect(page.locator('.read-say')).toContainText('not text');
    await page.keyboard.press('Escape');
    await stop(next);
    await user(page).click();
    await expect(page.locator('.read-say')).toHaveText(`The map server stopped. Run ${NAME} open again to read a file.`);
  }, { allow: /.*/ });
});

// A page in a file, and a shared page with the same map.
const shared = () => {
  const service = JSON.parse(process.env.PAGE_TESTS_SERVICE);
  return `${service.origin}/s/${service.shares.github.id}#k=${service.shares.github.key}`;
};
const NO_SERVER = {
  'a page in a file': () => `${fileUrl(pages().shopGithub)}#`,
  'a shared page': shared,
};
for (const [name, address] of Object.entries(NO_SERVER)) {
  for (const width of [1440, 390]) {
    test(`${name}: a file of the list opens on GitHub in a new tab, ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 850 });
      const { now } = snapshot(pages().shopGithub).codeLinks;
      await page.goto(address());
      await expect(page.locator('#map .box').first()).toBeAttached();
      if (width === 390) await page.click('#parts');
      const file = row(page, '/Cargo.toml');
      await expect(file.locator('.out')).toBeVisible();
      await expect(page.getByRole('treeitem', { name: /Cargo\.toml.*Opens on GitHub in a new tab/ })).toHaveCount(1);
      // On the name, beside the name, and with the keys.
      expect(await tabOf(page, () => file.locator('.name').click())).toBe(`${now}Cargo.toml`);
      expect(await tabOf(page, () => file.click({ position: { x: 4, y: 12 } }))).toBe(`${now}Cargo.toml`);
      expect(await tabOf(page, () => page.keyboard.press('Enter'))).toBe(`${now}Cargo.toml`);
      await expect(page.locator('.tree-say')).toBeEmpty();
      // Only a file with no part has the sign.
      expect(await page.locator('.row:not(.file) .out').count()).toBe(0);
      await expect(reader(page)).toHaveCount(0);
      await expect(file).toBeFocused();
    });

    test(`${name}: a file with a part keeps its card, which has the link, ${width} px`, async ({ page }) => {
      await page.setViewportSize({ width, height: 850 });
      const { codeLinks: { now }, now: { parts } } = snapshot(pages().shopGithub);
      const part = parts.find((own) => own.name === 'module:shop-core::money');
      await page.goto(`${address()}${address().endsWith('#') ? '' : '&'}sel=${part.name}`);
      await expect(label(page)).toHaveText(part.label);
      const link = page.locator('.card-buttons').getByRole('link', { name: 'Read the file on GitHub' });
      expect(await tabOf(page, () => link.click())).toBe(`${now}crates/shop-core/src/money.rs`);
      await expect(page.locator('.card-buttons > *').last()).toHaveText('Close');
      // It has the look of the button beside it; on a phone `Close` is the
      // `×` at the top (12h).
      const isPhone = name === 'a shared page' && width < 1024;
      const look = (own) => own.evaluate((node) => { const { height } = node.getBoundingClientRect(); const { fontSize, color, textDecorationLine } = getComputedStyle(node); return { height, color, textDecorationLine, fontSize }; });
      const { fontSize, ...own } = await look(link);
      expect(await look(page.locator('.card-buttons > *').last())).toEqual({ ...own, fontSize: isPhone ? '0px' : fontSize });
    });
  }
}

test('a page with no server and no address on GitHub says how to read a file', async ({ page }) => {
  await page.goto(`${fileUrl(pages().shop)}#`);
  await expect(page.locator('.row .out')).toHaveCount(0);
  await row(page, '/Cargo.toml').click();
  await expect(page.locator('.tree-say')).toHaveText(`To read a file, run "${NAME} open" on your own computer.`);
  await page.goto(`${fileUrl(pages().shop)}#sel=module:shop-core::money`);
  await expect(label(page)).toBeVisible();
  await expect(page.locator('.card-buttons a')).toHaveCount(0);
});

test('a removed file and a removed place have no text of now', async ({ page }) => {
  await page.goto(`${fileUrl(pages().shopGithub)}#view=change`);
  await expect(page.locator('.row.removed').first()).toBeAttached();
  expect(await page.locator('.row.removed .out').count()).toBe(0);
});
