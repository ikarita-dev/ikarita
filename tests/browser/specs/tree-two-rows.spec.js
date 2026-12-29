// Two fast clicks on two rows of the list "Parts" (12d, "A click, a double
// click and the keys"). The system can count them as one double click, for
// example at the border of the rows: each row still gets its own click.

const { test, expect } = require('../support/test');
const { pages, watch, open, shown } = require('../support/page');
const { reading } = require('../support/reading');

test.use({ offline: false });

const row = (page, key) => page.locator(`#aside .row[data-key="${key}"]`);
// The click number `count` of the system, at the name of a row.
async function press(page, key, count) {
  const box = await row(page, key).locator('.name').boundingBox();
  await page.mouse.move(box.x + 4, box.y + box.height / 2);
  await page.mouse.down({ clickCount: count });
  await page.mouse.up({ clickCount: count });
}
const details = (page) => page.evaluate(() => window.__details);
const listen = (page) => page.evaluate(() => {
  window.__details = [];
  window.addEventListener('click', (event) => window.__details.push(event.detail), true);
});

test('files: the second file shows, and a double click on a file shows it one time', async ({ page }) => {
  const asked = [];
  page.on('request', (request) => { if (new URL(request.url()).pathname === '/read') asked.push(JSON.parse(request.postData()).file); });
  await reading(page, { 'package.json': '{ "name": "shop" }\n', 'index.js': 'console.log(1);\n', 'a.md': 'One\n', 'b.md': 'Two\n' }, async () => {
    await listen(page);
    await press(page, '/a.md', 1);
    await press(page, '/b.md', 2);
    await expect(page.locator('#read-title')).toHaveText('b.md');
    await expect(page.locator('.read-document')).toHaveText('Two');
    await press(page, '/b.md', 3);
    expect(await details(page)).toEqual([1, 2, 3]);
    expect(asked).toEqual(['a.md', 'b.md']);
  });
});

test('parts: the second part is selected and does not open, then its own double click opens it', async ({ page }) => {
  const file = pages().shelf;
  const watched = await watch(page, file);
  await open(page, file, '');
  await listen(page);
  await press(page, 'crate:card-payments', 1);
  await press(page, 'crate:shelf', 2);
  expect(await shown(page)).toMatchObject({ open: null, sel: 'crate:shelf' });
  await press(page, 'crate:shelf', 3);
  expect(await shown(page)).toMatchObject({ open: 'crate:shelf', sel: null });
  expect(await details(page)).toEqual([1, 2, 3]);
  expect(await watched.all()).toEqual([]);
});
