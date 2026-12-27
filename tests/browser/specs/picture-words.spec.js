// The words of each picture of the page (20b; D266 to D269): an outside
// box shows its whole name, a path box names a folder with its `/`, a
// badge never repeats a word of line 1, and the line of facts counts the
// parts as the head does.

const { test, expect } = require('../support/test');
const { pages, watch, open, snapshot } = require('../support/page');

// The open part of each level of a page, '' for the first picture.
const opens = (file) => snapshot(file).levels.map((level) => (level.open === null ? '' : `open=${level.open}`));

test('an outside box shows its whole name on each picture', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  for (const hash of opens(file)) {
    await open(page, file, hash);
    const cut = await page.locator('#map .outside .label').evaluateAll((nodes) =>
      nodes.filter((node) => node.scrollWidth > node.clientWidth + 0.5).map((node) => node.textContent));
    expect(cut, hash).toEqual([]);
  }
  expect(await watched.all()).toEqual([]);
});

test('a path box names a folder with its slash, as the frame head and the tree do', async ({ page }) => {
  const file = pages().fleet;
  const watched = await watch(page, file);
  await open(page, file, 'open=dir:crates');
  await expect(page.locator('#map .path-box .label')).toHaveText([/./, 'crates/']);
  await expect(page.locator('#map .frame-head')).toContainText('crates/ · ');
  await expect(page.locator('#path .crumb').last()).toContainText('crates/');
  expect(await watched.all()).toEqual([]);
});

test('a badge never repeats the kind word or a chip of its box', async ({ page }) => {
  const file = pages().fleet;
  const watched = await watch(page, file);
  for (const hash of ['', 'open=dir:crates']) {
    await open(page, file, hash);
    const repeats = await page.locator('#map .box').evaluateAll((boxes) => boxes.flatMap((box) => {
      const said = [...box.querySelectorAll('.l1 .kind, .l1 .chip')]
        .flatMap((node) => node.textContent.toLowerCase().split(/\s+/));
      return [...box.querySelectorAll('.badge')]
        .filter((badge) => said.includes(badge.textContent.toLowerCase()))
        .map((badge) => `${box.dataset.part}: ${badge.textContent}`);
    }));
    expect(repeats, hash).toEqual([]);
  }
  // A Worker with an entry point of the type Worker keeps its chip only.
  await expect(page.locator('#map .box[data-part="crate:fleet-api"] .chip')).toContainText(['Worker']);
  await expect(page.locator('#map .box[data-part="crate:fleet-api"] .badge')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('the line of facts counts the parts as the head does, folders included', async ({ page }) => {
  for (const [file, hash] of [[pages().fleet, ''], [pages().fleet, 'open=dir:crates'], [pages().shop, '']]) {
    await open(page, file, hash);
    const head = await page.locator('#map .frame-head').textContent();
    const count = Number(/ · (\d+) (?:parts?|inside)(?: · |$)/.exec(head)[1]);
    const facts = await page.locator('#facts .facts-text').textContent();
    expect(facts.startsWith(count === 1 ? '1 part · ' : `${count} parts · `), `${hash}: ${facts}`).toBe(true);
    const earth = /(\d+) of (\d+) parts? ha(?:s|ve) no description/.exec(facts);
    if (earth) expect(Number(earth[2]), facts).toBe(count);
  }
});
