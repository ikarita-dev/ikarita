// The text of a hostile file (34a, "Safety"): the page makes no element of
// its HTML, runs nothing, loads nothing and breaks no rule of its content
// policy.

const { test, expect } = require('../support/test');
const { reading } = require('../support/reading');
const { trace } = require('../support/read-trace');

test.use({ offline: false });

const HOSTILE = `<h1>Shop</h1>
<script>window.__bad = 1</script>
<img src="https://outside.example/a.png" onerror="window.__bad=1">

# <img src=x onerror="window.__bad=1"> Title

text <img src=x onerror="window.__bad=1"> <svg onload="window.__bad=1"></svg> <a href="javascript:window.__bad=1">raw</a>

[one](javascript:window.__bad=1) [two](data:text/html,a) [three](file:///etc/hosts) [four](//outside.example) [five](JAVASCRIPT:window.__bad=1)

[good](https://outside.example/?a="onclick="window.__bad=1) <mailto:a@outside.example>

![An image](https://outside.example/b.png "title") ![](javascript:window.__bad=1)

\`<b>code</b>\`

| <img src=x onerror="window.__bad=1"> |
|---|
| <iframe src="https://outside.example"></iframe> |

<iframe srcdoc="<script>parent.__bad=1</script>"></iframe>
<form action="https://outside.example"><input name=a><button>b</button></form>
<style>* { display: none }</style>

# map

[to the heading](#map)

&lt;script&gt;window.__bad = 1&lt;/script&gt;
`;

test('a hostile Markdown file is only text', async ({ page }) => {
  const outside = [];
  page.on('request', (request) => { if (!request.url().startsWith('http://127.0.0.1:')) outside.push(request.url()); });
  await reading(page, {
    'package.json': '{ "name": "shop" }\n',
    'index.js': 'console.log(1);\n',
    'README.md': HOSTILE,
    'page.html': '<script>window.__bad = 1</script><img src=x onerror="window.__bad=1">\n',
  }, async () => {
    await page.locator('.tree [data-key="/README.md"]').click();
    const document = page.locator('.read-document');
    await expect(document.locator('h1').first()).toHaveText('Shop');
    await expect(document.locator('script, img, svg, iframe, form, button, style, object, embed, [onerror], [onload], [onclick], [style], [id], [src]')).toHaveCount(0);
    const links = await document.locator('a').evaluateAll((all) => all.map((link) => link.getAttribute('href')));
    expect(links).toEqual(['https://outside.example/?a="onclick="window.__bad=1', 'mailto:a@outside.example', '#']);
    await expect(document.locator('.read-lost')).toHaveCount(5);
    await expect(document.locator('.read-image').first()).toHaveText('Image: An image (https://outside.example/b.png)');
    await expect(document.locator('p').last()).toHaveText('<script>window.__bad = 1</script>');
    // A heading with the name of an element of the page changes nothing.
    await document.locator('a', { hasText: 'to the heading' }).click();
    await expect(document.locator('h1').last()).toBeFocused();
    await page.keyboard.press('Escape');
    await page.locator('.tree [data-key="/page.html"]').click();
    await expect(page.locator('.read-text')).toHaveText('<script>window.__bad = 1</script><img src=x onerror="window.__bad=1">');
    expect(await page.evaluate(() => window.__bad)).toBeUndefined();
    expect(outside).toEqual([]);
  });
});

// A guard against a hang, and no limit of the speed (as D800): alone, this test
// takes 3 to 4 s in Firefox, and with other work on the computer 27 s.
const HANG = 40_000;

test('a very large and a very deep file open', async ({ page }) => {
  test.setTimeout(3 * HANG);
  await reading(page, {
    'package.json': '{ "name": "shop" }\n',
    'index.js': 'console.log(1);\n',
    'lines.txt': 'a\n'.repeat(400_000),
    'many.md': 'a *b*\n\n'.repeat(20_000),
    'deep.md': `${'> '.repeat(500)}a\n`,
    'large.txt': 'a'.repeat(1_000_001),
  }, async () => {
    const seen = await trace(page);
    try {
      const open = (name) => page.locator(`.tree [data-key="/${name}"]`).click();
      await open('lines.txt');
      await expect(page.locator('.read-text')).toBeVisible({ timeout: HANG });
      await open('many.md');
      await expect(page.locator('.read-document')).toBeVisible({ timeout: HANG });
      await open('deep.md');
      await expect(page.locator('.read-say')).toHaveText('This document has more than 64 levels inside each other, so here is its plain text.');
      await expect(page.locator('.read-text')).toBeVisible();
      await open('large.txt');
      await expect(page.locator('.read-say')).toHaveText('This file is larger than 1 MB, so its text does not show here.');
    } catch (error) {
      // It failed 2 times in 43 rounds of WebKit on Linux, with no known cause.
      console.log(`What the page and the server did:\n  ${await seen.report()}`);
      throw error;
    }
  });
});
