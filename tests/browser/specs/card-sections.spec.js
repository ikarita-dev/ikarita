// No section of a card is lower than its content (12e). A class of a small
// box gave its height to the section "What it does", and only the first line
// of the description showed: a text that is cut is still in the page, so the
// tests of the words passed.

const fs = require('node:fs');
const { test, expect } = require('../support/test');
const { pages, snapshotText, fileUrl } = require('../support/page');

const LONG = Array.from({ length: 6 }, (_, at) => `Paragraph ${at + 1} says what this part does for the app, in words that need more than one line of the card.`).join('\n\n');
// The pictures: the crates of a workspace, the request of a Rails app, the
// folder of its controllers and of its browser code, and an old map.
const PICTURES = {
  'the picture of a repository': 'shop',
  'the picture of a request': 'railsRoutes',
  'the services of an app': 'railsServices',
  'a map of an older version': 'olderMap',
};

// The page with a long description for each part.
function described(name, info) {
  const own = snapshotText(pages()[name]);
  const data = JSON.parse(own);
  for (const part of data.now.parts) {
    if (!part.description) part.description = { summary: LONG.split('\n')[0], descriptionFile: null, manifestDescription: null, docComment: null };
    part.description.docComment = { text: LONG, place: { path: 'a.rb', line: 1 }, lastLine: 9 };
  }
  const file = info.outputPath(`${name}.html`);
  fs.writeFileSync(file, fs.readFileSync(pages()[name], 'utf8').replace(own, () => JSON.stringify(data).replaceAll('<', '\\u003c')));
  return { file, names: data.now.parts.map((part) => part.name) };
}

// The sections, and each text in them, that hide a part of their content.
const cut = (page) => page.locator('.card').evaluate((card) => [...card.querySelectorAll('.card-section, .card-section *')]
  .filter((own) => own instanceof HTMLElement && own.clientHeight > 0 && (own.scrollHeight > own.clientHeight + 1 || own.scrollWidth > own.clientWidth + 1))
  .filter((own) => own.matches('.card-section') || getComputedStyle(own).overflow !== 'visible')
  .map((own) => `${own.className} ${own.clientWidth}x${own.clientHeight} of ${own.scrollWidth}x${own.scrollHeight}`));

for (const [words, name] of Object.entries(PICTURES)) {
  for (const width of [1440, 390]) {
    test(`${words}: no section of a card is cut, ${width} px`, async ({ page }, info) => {
      const { file, names } = described(name, info);
      await page.setViewportSize({ width, height: 850 });
      let long = 0;
      // At most 40 parts of each picture, from each place of the list.
      const every = Math.ceil(names.length / 40);
      for (const [at, part] of names.filter((_, number) => number % every === 0).entries()) {
        const view = ['structure', 'change', 'impact'][at % 3];
        await page.goto('about:blank');
        await page.goto(`${fileUrl(file)}#view=${view}&sel=${part}`);
        await expect(page.locator('.card .card-section').first()).toBeAttached();
        expect(await cut(page), `${part}, ${view}`).toEqual([]);
        long += await page.locator('.card .doc', { hasText: 'Paragraph 6' }).count();
      }
      expect(long).toBeGreaterThan(3);
    });
  }
}
