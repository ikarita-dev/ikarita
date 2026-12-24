// The marks of the impact view (12g, "The automatic check of the page", 8;
// 07d, "Where the walk runs"): for each level and each part that the page
// can select, the marks that the script draws on the boxes and the lines
// are the marks of the reference walk of the core, `expected/impact.json`.

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { EXAMPLES } = require('../support/repo');
const { pages, snapshot, canonical, watch, open, pace } = require('../support/page');

// Goes to the position, then gives the address and the marks on the
// drawing, in the form of `impact.json`. It runs in the page.
async function marksAt(text) {
  const done = new Promise((resolve) => { window.addEventListener('hashchange', resolve, { once: true }); });
  window.location.hash = text;
  await done;
  const mark = (node) => `${node.classList.contains('i-uses') ? 'uses' : 'used-by'}-${node.classList.contains('direct') ? 'direct' : 'indirect'}`;
  const order = (...keys) => (a, b) => {
    for (const key of keys) if (a[key] !== b[key]) return a[key] < b[key] ? -1 : 1;
    return 0;
  };
  const boxes = [...document.querySelectorAll('#map .box.marked')]
    .map((box) => ({ part: box.dataset.part, mark: mark(box) })).sort(order('part'));
  const lines = [...document.querySelectorAll('#map .line.marked')]
    .map((line) => ({ from: line.dataset.from, to: line.dataset.to, mark: mark(line) })).sort(order('from', 'to'));
  return { hash: window.location.href.split('#')[1], marks: { boxes, lines } };
}

for (const [example, name] of [['example-shop', 'shop'], ['example-fleet', 'fleet']]) {
  test(`the impact marks of ${example} are the marks of the core`, async ({ page }) => {
    test.setTimeout(300_000);
    const file = pages()[name];
    const data = snapshot(file);
    // The page names a file with no part by the key of its row in the list.
    const text = fs.readFileSync(path.join(EXAMPLES, example, 'expected', 'impact.json'), 'utf8');
    const expected = JSON.parse(text.replaceAll('"file:', '"/'));
    const key = (item) => item.part || `${item.from}\n${item.to}`;
    const byKey = (a, b) => (key(a) < key(b) ? -1 : 1);
    for (const item of expected.flatMap((level) => level.selected)) for (const list of [item.boxes, item.lines]) list.sort(byKey);
    expect(expected.map((level) => level.open)).toEqual(data.levels.map((level) => level.open));
    const watched = await watch(page, file);
    await open(page, file, '');
    const cases = expected.flatMap((level) => level.selected.map((item) => ({
      text: canonical({ view: 'impact', open: level.open, sel: item.part }, data.homeOpen),
      expected: { boxes: item.boxes, lines: item.lines },
    })));
    const results = [];
    for (const item of cases) {
      results.push(await page.evaluate(marksAt, item.text));
      await pace(page);
    }
    expect(results.length).toBe(cases.length);
    cases.forEach((item, at) => {
      expect.soft(results[at].hash, item.text).toBe(item.text);
      expect.soft(results[at].marks, item.text).toEqual(item.expected);
    });
    expect(await watched.all()).toEqual([]);
  });
}
