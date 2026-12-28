// The content folders and the static folders on the page (28a, 28b, needs
// 13 to 23): the facts in place of a description, no count of the folder,
// the pages and the changed files on lines, the folder in `Code`, and the
// word of a line.

const { test, expect } = require('../support/test');
const { pages, watch, open } = require('../support/page');

const CONTENT = 'content-folder:content';
const PUBLIC = 'static-folder:public';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const spaces = (text) => text.replace(/\u00a0/g, ' ');

test('the first picture shows the content folder below the folders of its App, with its files', async ({ page }) => {
  const file = pages().content;
  const watched = await watch(page, file);
  await open(page, file, 'open=');
  const content = box(page, CONTENT);
  await expect(content.locator('.summary')).toHaveText(/^files 3\s\.mdx, 1\s\.md$/);
  const [lib, folder] = [await box(page, 'js-folder:lib').boundingBox(), await content.boundingBox()];
  expect(folder.y).toBeGreaterThan(lib.y + lib.height);
  await expect(page.locator(`#map .line.approximate[data-from="js-folder:lib"][data-to="${CONTENT}"] title`))
    .toHaveText('lib uses content — approximate, reads content, 1 relation of a part inside');
  expect(await watched.all()).toEqual([]);
});

test('the static folder is inside its App, with its files and no description asked for', async ({ page }) => {
  await open(page, pages().content, 'open=js-app:.');
  const folder = box(page, PUBLIC);
  await expect(folder).toContainText('5 files');
  await expect(folder.locator('.none')).toHaveCount(0);
  // The pages get their text from the content folder (33g, D913).
  await expect(page.locator('#map .line:not(.quiet-line)[data-from="js-folder:app"][data-to="js-folder:lib"]')).toHaveCount(1);
  await expect(page.locator(`#map .line:not(.quiet-line)[data-from="js-folder:lib"][data-to="${CONTENT}"]`)).toHaveCount(1);
  await expect(page.locator('#map .line-word', { hasText: /^reads content$/ })).toHaveCount(1);
  // One of the two folders with code has no description; the static folder
  // is in neither number (D503).
  await expect(page.locator('#facts .facts-text')).toContainText('1 of 2 parts has no description');
  await page.click('#facts .legend-button');
  await expect(page.locator('#legend .word-entry .words').last()).toContainText('This map has 6 of 12 parts with no description.');
});

test('the card of a content folder has its facts, its pages on lines and its folder', async ({ page }) => {
  await open(page, pages().content, `open=&sel=${CONTENT}`);
  const card = page.locator('.card');
  await expect(card.locator('.about .card-heading')).toHaveText('Facts');
  expect((await card.locator('.about .fact').allTextContents()).map(spaces)).toEqual([
    'files 3 .mdx, 1 .md', 'folders lessons', 'shown at (approximate) /learn/learn/[slug]GET /api/search',
  ]);
  const lines = card.locator('.about .fact').last().locator('div');
  await expect(lines).toHaveText(['/learn', '/learn/[slug]', 'GET /api/search']);
  const tops = await lines.evaluateAll((all) => all.map((line) => line.getBoundingClientRect().top));
  expect(tops[0] < tops[1] && tops[1] < tops[2]).toBe(true);
  await expect(card.locator('.not-known')).toHaveCount(0);
  await expect(card.locator('.used-for .how')).toHaveText('reads content');
  const place = card.locator('.code .place');
  await expect(place).toHaveText('content/');
  await expect(place).toHaveAttribute('href', /^https:\/\/github\.com\/example-org\/example-shop\/tree\/[0-9a-f]{40}\/content\/$/);
});

test('a folder that is not committed has no link', async ({ page }) => {
  await open(page, pages().contentNotCommitted, `open=&sel=${CONTENT}`);
  await expect(page.locator('.card .code .place')).toHaveText('content/');
  await expect(page.locator('.card .code a.place')).toHaveCount(0);
});

test('the card of a static folder has all groups, its path and its page', async ({ page }) => {
  await open(page, pages().content, `open=js-app:.&sel=${PUBLIC}`);
  const card = page.locator('.card');
  expect((await card.locator('.about .fact').allTextContents()).map(spaces)).toEqual([
    'files 2 .svg, 1 .html, 1 .txt, 1 other', 'folders fonts, help, icons', 'served at /',
  ]);
  await expect(card.locator('.about .card-heading')).toHaveText('Facts');
  await expect(card.locator('.no-description')).toHaveCount(0);
  await expect(card.locator('.entry-label')).toHaveText('/help/a.html');
});

test('the impact view of the content folder marks the file that reads it', async ({ page }) => {
  await open(page, pages().content, `view=impact&open=js-folder:lib&sel=${CONTENT}`);
  await expect(box(page, 'js-file:lib/content.ts')).toHaveClass(/i-usedby/);
});

test('a line to the App of a static folder names the folder', async ({ page }) => {
  await open(page, pages().contentCases, 'open=&sel=js-app:apps/web');
  const title = page.locator('#map .line[data-from="js-app:apps/web"][data-to="js-app:apps/shop"] title');
  await expect(title).toHaveText('web uses shop — approximate, reads public, 1 relation of a part inside');
  await expect(page.locator('.card .uses .how')).toHaveText('approximate: reads public, 1 relation of a part inside');
});

test('the card of a changed content folder lists five changed files, then the rest', async ({ page }) => {
  const folder = 'content-folder:apps/lessons/content';
  await open(page, pages().contentCases, `view=change&open=js-app:apps/lessons&sel=${folder}`);
  await expect(box(page, folder)).toHaveClass(/m-changed/);
  await expect(box(page, 'js-folder:apps/lessons/lib')).toHaveClass(/m-affected/);
  const files = page.locator('.card .about .fact').first();
  await expect(files).toContainText('7 files changed:');
  const shown = files.locator('div:visible');
  const five = [1, 2, 3, 4, 5].map((n) => `apps/lessons/content/lessons/lesson-0${n}.mdx`);
  await expect(shown).toHaveText(five);
  // The rest opens with one click (D1113).
  await files.getByText('+2 more', { exact: true }).click();
  await expect(shown).toHaveText([...five, 'apps/lessons/content/lessons/lesson-07.mdx', 'apps/lessons/content/lessons/lesson-10.mdx']);
  // Only the change view lists them.
  await open(page, pages().contentCases, `open=js-app:apps/lessons&sel=${folder}`);
  await expect(page.locator('.card .about .fact').first()).toContainText('files');
  await expect(page.locator('.card .about')).not.toContainText('changed');
});
