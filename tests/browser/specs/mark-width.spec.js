// A mark never gets smaller (12c, D1114): in a full row and in a small box
// the text gives way, with `…`. Each state, on the five maps of the page
// Examples.

const { test, expect } = require('../support/test');
const { EXAMPLES, mapOf, pageOf } = require('../support/examples');

const STATES = ['new', 'changed', 'removed', 'may-be-affected'];

// In the page: the marks that have not all their room, and what goes out of
// its row.
function narrow() {
  const found = [];
  const say = (node, what) => found.push(`${node.className} ${what}: ${node.parentElement.textContent}`);
  const all = [...document.querySelectorAll('.row-sign, .mark-word, .tmark')];
  for (const node of all) {
    if (node.scrollWidth > node.clientWidth) say(node, 'cut');
    // The sign alone has the width that its style says.
    const least = node.matches('.tmark') ? 17 : node.matches('.row-sign, .small:not(.quiet-box) .mark-word') ? 14 : 0;
    if (node.offsetWidth < least) say(node, `${node.offsetWidth} of ${least}`);
  }
  for (const row of document.querySelectorAll('.frame-row')) if (row.scrollWidth > row.clientWidth) say(row, 'full');
  return { found, signs: document.querySelectorAll('.row-sign').length, words: document.querySelectorAll('.mark-word').length };
}

for (const name of EXAMPLES) {
  test(`each mark of ${name} has all its width, in each state`, async ({ page }, info) => {
    test.setTimeout(90_000);
    const data = mapOf(name);
    const show = async (as) => {
      await page.goto(`${pageOf(data, info.outputPath(`${name}-${as}.html`))}#view=change`);
      await expect(page.locator('#map .box').first()).toBeAttached();
    };
    await show('now');
    expect((await page.evaluate(narrow)).found).toEqual([]);
    // Then each row and each box has a mark.
    const rows = await page.locator('.frame-row').evaluateAll((all) => all.map((row) => row.dataset.path));
    const boxes = [...new Set(await page.locator('#map .box').evaluateAll((all) => all.map((box) => box.dataset.part)))];
    data.change.parts[0].files = rows.map((path) => (path.endsWith('/') ? `${path}a` : path));
    for (const state of STATES) {
      const level = data.change.levels.find((own) => own.open === data.homeOpen);
      level.boxes = boxes.map((part) => ({ part, mark: state }));
      await show(state);
      const { found, signs, words } = await page.evaluate(narrow);
      expect(found, state).toEqual([]);
      expect(signs, state).toBe(rows.length);
      expect(words, state).toBeGreaterThan(5);
    }
  });
}
