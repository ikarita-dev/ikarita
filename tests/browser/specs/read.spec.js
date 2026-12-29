// The text of a file over the map (34a), in Chromium, Firefox and WebKit, on
// a real repository with the local server. The hostile files are in
// `read-hostile.spec.js`.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { NAME } = require('../support/repo');
const { reading, noProblems } = require('../support/reading');
const { stop } = require('../support/serve');
const { pages, fileUrl } = require('../support/page');

test.use({ offline: false });

const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'lib/index.js': '// Starts the shop.\nimport { cart } from "./cart.js";\nconsole.log(cart);\n',
  'lib/cart.js': `export const cart = () => 1;\n${'// a line\n'.repeat(200)}`,
  'README.md': '---\ntitle: The shop\ntype: Guide\n---\nHow to start. See [the plan](docs/plan.md#second-part), [line 90](lib/cart.js#L90), [below](#below), [nowhere](gone.md) and [outside](https://outside.example/a).\n\n'
    + `| # | Name |\n|---|---|\n| 1 | A cart |\n\n- [x] done\n- [ ] open\n\n${'text\n\n'.repeat(60)}## Below\n\nend\n`,
  'docs/plan.md': `# Plan\n\n${'text\n\n'.repeat(60)}## Second part\n\nBack to [the start](../README.md).\n`,
  'docs/wide.md': `# Wide\n\n|${' a long name of a column |'.repeat(30)}\n|${'---|'.repeat(30)}\n|${' value |'.repeat(30)}\n\n\`\`\`\n${'word '.repeat(80)}\n\`\`\`\n`,
  'docs/empty.txt': '',
  '.env': 'TOKEN=HIDDEN-VALUE\n',
};

const row = (page, key) => page.locator(`.tree [data-key="${key}"]`);
const reader = (page) => page.locator('.read');
const title = (page) => page.locator('.read-title');
const focused = (page) => page.evaluate(() => document.activeElement.dataset.key);
const hash = (page) => page.evaluate(() => window.location.hash);
const shownRows = (page) => page.locator('.tree .row.shown').evaluateAll((rows) => rows.map((item) => item.dataset.key));

test('a click on a Markdown file opens the document; Escape goes back to its row', async ({ page }) => {
  await reading(page, FILES, async () => {
    const before = await hash(page);
    await row(page, '/README.md').click();
    await expect(page.getByRole('region', { name: 'README.md' })).toBeVisible();
    await expect(page.locator('.read-body')).toBeFocused();
    // The front matter is one closed line, and gives the title.
    await expect(page.locator('.read-front')).not.toHaveAttribute('open');
    await expect(page.locator('.read-front summary')).toHaveText('Front matter · The shop');
    await expect(page.locator('.read-document h1')).toHaveText('The shop');
    await page.locator('.read-front summary').click();
    await expect(page.locator('.read-front pre')).toHaveText('title: The shop\ntype: Guide');
    await expect(page.locator('.read-document input')).toHaveCount(2);
    await expect(page.getByRole('checkbox', { name: 'Not done' })).not.toBeChecked();
    // A column follows its content.
    const [number, name] = await page.locator('.read-document th').evaluateAll((cells) => cells.map((cell) => cell.offsetWidth));
    expect(number).toBeLessThan(name);
    expect(number).toBeLessThan(40);
    expect(await shownRows(page)).toEqual(['/README.md']);
    // The mark stays when the list draws its rows again.
    await row(page, 'dir:docs').locator('.chev').click();
    await expect(row(page, '/docs/plan.md')).toBeVisible();
    await expect.poll(() => shownRows(page)).toEqual(['/README.md']);
    await page.keyboard.press('Escape');
    await expect(reader(page)).toBeHidden();
    expect(await shownRows(page)).toEqual([]);
    expect(await hash(page)).toBe(before);
  });
});

test('the focus goes back to the row, with the mouse and with the keys', async ({ page }) => {
  await reading(page, FILES, async () => {
    await row(page, '/README.md').click();
    await expect(page.locator('.read-body')).toBeFocused();
    await page.keyboard.press('Escape');
    await expect(reader(page)).toBeHidden();
    expect(await focused(page)).toBe('/README.md');
    await page.keyboard.press('ArrowDown');
    expect(await focused(page)).toBe('/package.json');
    await page.keyboard.press('Enter');
    await expect(title(page)).toHaveText('package.json');
    await expect(page.locator('.read-text')).toHaveText('{ "name": "shop" }');
    await page.getByRole('button', { name: 'Close' }).focus();
    await page.keyboard.press('Enter');
    await expect(reader(page)).toBeHidden();
    expect(await focused(page)).toBe('/package.json');
  });
});

test('a part keeps its card and its place; its card opens the text with line numbers', async ({ page }) => {
  await reading(page, FILES, async () => {
    await page.goto(`${page.url().split('#')[0]}#sel=js-file:lib/cart.js`);
    await expect(page.locator('.card-label')).toHaveText('cart.js');
    await expect(reader(page)).toBeHidden();
    await page.locator('.card-button', { hasText: 'Read the file' }).click();
    await expect(title(page)).toHaveText('lib/cart.js');
    await expect(page.locator('.read-numbers')).toHaveText(/^1\n2\n[^]*\n201\n$/, { useInnerText: false });
    expect(await shownRows(page)).toEqual(['js-file:lib/cart.js']);
    // One look for the mark of each file.
    const look = () => page.locator('.tree .row.shown').evaluate((item) => [getComputedStyle(item).backgroundColor, getComputedStyle(item).outline]);
    await page.mouse.move(900, 500);
    const part = await look();
    await row(page, '/README.md').click();
    await expect(title(page)).toHaveText('README.md');
    await page.mouse.move(900, 500);
    await page.locator('.read-body').focus();
    expect(await look()).toEqual(part);
    expect(await row(page, 'js-file:lib/cart.js').evaluate((item) => getComputedStyle(item).backgroundColor)).toBe('rgba(0, 0, 0, 0)');
    await page.keyboard.press('Escape');
    await expect(reader(page)).toBeHidden();
    // The card is still there.
    await expect(page.locator('.card-label')).toHaveText('cart.js');
  });
});

test('a link opens another file, a heading or a line; Back goes to the text before', async ({ page }) => {
  await reading(page, FILES, async () => {
    await row(page, '/README.md').click();
    const outside = page.locator('.read-document a', { hasText: 'outside' });
    await expect(outside).toHaveAttribute('target', '_blank');
    await expect(outside).toHaveAttribute('rel', 'noopener noreferrer');
    await expect(page.locator('.read-lost')).toHaveText('nowhere');
    const top = () => page.locator('.read-body').evaluate((body) => body.scrollTop);
    await page.locator('.read-document a', { hasText: 'below' }).click();
    await expect(page.locator('.read-document h2')).toBeFocused();
    expect(await top()).toBeGreaterThan(500);
    await page.locator('.read-body').evaluate((body) => { body.scrollTop = 40; });
    await page.locator('.read-document a', { hasText: 'the plan' }).click();
    await expect(title(page)).toHaveText('docs/plan.md');
    await expect(page.locator('.read-document h2')).toBeInViewport();
    await page.getByRole('button', { name: 'Back' }).click();
    await expect(title(page)).toHaveText('README.md');
    expect(await top()).toBe(40);
    await expect(page.getByRole('button', { name: 'Back' })).toBeHidden();
    await page.locator('.read-document a', { hasText: 'line 90' }).click();
    await expect(page.locator('.read-numbers b')).toHaveText('90');
    await expect(page.locator('.read-numbers b')).toBeInViewport();
    await page.keyboard.press('Escape');
    await expect(reader(page)).toBeHidden();
    expect(await focused(page)).toBe('/README.md');
  });
});

test('Back of the browser goes to the text before, then to the map, and Forward to the text', async ({ page }) => {
  await reading(page, FILES, async () => {
    const start = await hash(page);
    await page.locator('#views [data-view="impact"]').click();
    const there = await hash(page);
    expect(there).not.toBe(start);
    await row(page, '/README.md').click();
    await expect(title(page)).toHaveText('README.md');
    await row(page, '/package.json').click();
    await expect(title(page)).toHaveText('package.json');
    await page.goBack();
    await expect(title(page)).toHaveText('README.md');
    await page.goBack();
    await expect(reader(page)).toBeHidden();
    expect(await hash(page)).toBe(there);
    await page.goForward();
    await expect(title(page)).toHaveText('README.md');
    await expect(reader(page)).toBeVisible();
    await page.keyboard.press('Escape');
    await expect(reader(page)).toBeHidden();
    await expect.poll(() => page.evaluate(() => window.history.state)).toBeNull();
    // No entry of a text is left between the two positions.
    await page.goBack();
    await expect.poll(() => hash(page)).toBe(start);
  });
});

test('the views and the path at the top close the text and show the picture', async ({ page }) => {
  await reading(page, FILES, async () => {
    const open = async () => {
      await row(page, '/README.md').click();
      await expect(reader(page)).toBeVisible();
    };
    for (const view of ['change', 'impact', 'structure', 'structure']) {
      await open();
      await page.locator(`#views [data-view="${view}"]`).click();
      await expect(reader(page)).toBeHidden();
      await expect(page.locator(`#views [data-view="${view}"]`)).toHaveAttribute('aria-selected', 'true');
      await expect(page.locator('.stage')).not.toHaveAttribute('inert');
      await expect.poll(() => page.evaluate(() => window.history.state)).toBeNull();
    }
    await open();
    await page.locator('#path button').first().click();
    await expect(reader(page)).toBeHidden();
    await expect.poll(() => page.evaluate(() => window.history.state)).toBeNull();
    // A row with a place in the picture, too, and the name of the tool.
    await open();
    await row(page, 'dir:docs').click();
    await expect(reader(page)).toBeHidden();
    await open();
    await page.locator('#home').click();
    await expect(reader(page)).toBeHidden();
  });
});

test('the text is the one of now, and a file that cannot show says why', async ({ page }) => {
  await reading(page, FILES, async ({ repo, server }) => {
    await row(page, '/package.json').click();
    await expect(page.locator('.read-text')).toHaveText('{ "name": "shop" }');
    fs.writeFileSync(path.join(repo.root, 'package.json'), '{ "name": "new" }\n');
    await row(page, '/package.json').click();
    await expect(page.locator('.read-text')).toHaveText('{ "name": "new" }');
    await row(page, '/.env').click();
    await expect(page.locator('.read-say')).toHaveText(`${NAME} does not show this kind of file, because it usually holds a password or a key.`);
    expect(await page.content()).not.toContain('HIDDEN-VALUE');
    await row(page, 'dir:docs').click();
    await row(page, '/docs/empty.txt').click();
    await expect(page.locator('.read-say')).toHaveText('This file is empty.');
    await stop(server);
    await row(page, '/README.md').click();
    await expect(page.locator('.read-say')).toHaveText(`The map server stopped. Run ${NAME} open again to read a file.`);
    await page.keyboard.press('Escape');
    await expect(reader(page)).toBeHidden();
    // The browser writes the failed request in its console.
  }, { allow: /.*/ });
});

for (const [width, ground] of [[1440, 'ink'], [1440, 'paper'], [1024, 'ink'], [1024, 'paper'], [390, 'ink'], [390, 'paper']]) {
  test(`a wide table and a long line scroll in their own box, ${width} px, ${ground}`, async ({ page }) => {
    await reading(page, FILES, async () => {
      await page.locator(`#ground [data-ground="${ground}"]`).click();
      await row(page, 'dir:docs').click();
      await page.setViewportSize({ width, height: 800 });
      if (width < 1024) {
        await page.locator('.phone-ready').waitFor();
        await page.locator('#parts').click();
      }
      await row(page, '/docs/wide.md').click();
      await expect(page.locator('.read-document h1')).toHaveText('Wide');
      const wide = await page.evaluate(() => {
        const of = (selector) => { const { scrollWidth, clientWidth } = document.querySelector(selector); return scrollWidth - clientWidth; };
        const box = document.querySelector('.read').getBoundingClientRect();
        return { body: of('.read-body'), table: of('.read-table'), code: of('.read-block'), left: box.left, right: box.right };
      });
      expect(wide.body).toBe(0);
      expect(wide.table).toBeGreaterThan(0);
      expect(wide.code).toBeGreaterThan(0);
      expect(wide.left).toBe(width < 800 ? 0 : 256);
      expect(wide.right).toBe(width);
      await page.keyboard.press('Tab');
      await expect(page.locator('.read-table')).toBeFocused();
      await page.keyboard.press('Escape');
      await expect(reader(page)).toBeHidden();
      // On a phone the list is still there, for the next file.
      await expect(row(page, '/docs/wide.md')).toBeVisible();
    });
  });
}

for (const [width, ground] of [[1440, 'ink'], [1440, 'paper'], [390, 'ink'], [390, 'paper']]) {
  test(`the line next to the numbers goes to the bottom of the text, ${width} px, ${ground}`, async ({ page }) => {
    const files = {
      'short.txt': 'one\ntwo\n',
      'wide.txt': `${'a long line '.repeat(200)}\n`,
      'long.txt': 'a line\n'.repeat(300),
      // Too deep for a document: a sentence, then the text with its number.
      'deep.md': `${'> '.repeat(500)}a\n`,
    };
    await reading(page, { 'package.json': '{ "name": "shop" }\n', 'index.js': 'console.log(1);\n', ...files }, async () => {
      await page.locator(`#ground [data-ground="${ground}"]`).click();
      for (const file of Object.keys(files)) {
        await page.setViewportSize({ width: 1440, height: 850 });
        await row(page, `/${file}`).click();
        await expect(title(page)).toHaveText(file);
        await page.setViewportSize({ width, height: 850 });
        const at = await page.locator('.read-body').evaluate((body) => {
          const side = body.querySelector('.read-numbers');
          const look = getComputedStyle(side);
          const below = () => body.getBoundingClientRect().top + body.clientHeight - side.getBoundingClientRect().bottom;
          const start = below();
          body.scrollTop = body.scrollHeight;
          return { start, end: below(), scroll: body.scrollHeight - body.clientHeight, line: look.borderRightWidth, seen: look.borderRightColor !== look.backgroundColor };
        });
        expect(at.start, file).toBeLessThan(1);
        expect(Math.abs(at.end), file).toBeLessThan(1);
        expect([at.line, at.seen]).toEqual(['1px', true]);
        // A short file does not scroll.
        if (file === 'long.txt') expect(at.scroll, file).toBeGreaterThan(0);
        else expect(at.scroll, file).toBe(0);
        await page.keyboard.press('Escape');
      }
    });
  });
}

test('a page with no server says where the text shows, and holds no text of a file', async ({ page }) => {
  const problems = await noProblems(page);
  for (const name of ['shop', 'shopLocal']) {
    const file = pages()[name];
    expect(fs.readFileSync(file, 'utf8')).not.toContain('function makeReader');
    await page.goto(fileUrl(file));
    await expect(page.locator('.tree-say')).toBeEmpty();
    await row(page, '/Cargo.toml').click();
    await expect(page.locator('.tree-say')).toHaveText(`To read a file, run "${NAME} open" on your own computer.`);
    expect(await focused(page)).toBe('/Cargo.toml');
    await expect(reader(page)).toHaveCount(0);
  }
  expect(await problems()).toEqual([]);
});
