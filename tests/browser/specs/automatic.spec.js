// The automatic check of the page (12g, "The automatic check of the
// page"): for each page, each level and each view, on ink and on paper,
// in windows of 1440 × 900 and 1280 × 800, the checks 1 to 7. In the impact
// view also with each box of the level selected on `example-shop`, and with
// the first box of each row on `example-fleet`. Check 8 is in
// `impact.spec.js`.

const { test, expect } = require('../support/test');
const { inPage, afterFit } = require('../support/checks');
const { pages, snapshot, canonical, shownLevels, watch, open, goTo, shown } = require('../support/page');

const WINDOWS = [{ width: 1440, height: 900 }, { width: 1280, height: 800 }];

// The boxes of now of a level that the impact view selects in turn: each
// box (and the open part), or the first box of each row.
function impactSelections(level, each) {
  const now = level.places.boxes.filter((place) => !place.changeOnly);
  if (each) return now.map((place) => place.part.replace(/^file:/, '/')).concat(level.open === null ? [] : [level.open]);
  const rows = new Map();
  for (const place of now) {
    if (!rows.has(place.y) || rows.get(place.y).x > place.x) rows.set(place.y, place);
  }
  return [...rows.keys()].sort((a, b) => a - b).map((y) => rows.get(y).part);
}

// Each combination of a page: its position and a name for the report.
function combinations(data, each) {
  const list = [];
  for (const level of shownLevels(data)) {
    for (const view of ['structure', 'change', 'impact']) {
      list.push({ view, open: level.open, sel: null, legend: true });
    }
    for (const sel of impactSelections(level, each)) list.push({ view: 'impact', open: level.open, sel });
  }
  return list.map((item) => ({ ...item, text: canonical(item, data.homeOpen) }));
}

for (const [example, key, each] of [['example-shop', 'shop', true], ['example-fleet', 'fleet', false],
  ['a CakePHP app', 'library', true], ['a Laravel app', 'orders', true]]) {
  for (const ground of ['ink', 'paper']) {
    for (const size of WINDOWS) {
      test(`${example} on ${ground} in ${size.width} × ${size.height}`, async ({ page }) => {
        test.setTimeout(600_000);
        const file = pages()[key];
        const data = snapshot(file);
        await page.setViewportSize(size);
        const watched = await watch(page, file);
        await open(page, file, '');
        if (ground === 'paper') await page.click('#ground [data-ground="paper"]');
        await expect(page.locator('html')).toHaveAttribute('data-ground', ground);
        const problems = [];
        const reload = ground === 'ink' && size.width === 1440;
        for (const combo of combinations(data, each)) {
          await goTo(page, combo.text);
          const label = `[${combo.text || 'home'}]`;
          // 7. The address is the canonical text of the position.
          const now = await shown(page);
          const expected = { view: combo.view, open: combo.open, sel: combo.sel, hash: combo.text };
          const got = { view: now.view, open: now.open, sel: now.sel, hash: now.hash };
          if (JSON.stringify(got) !== JSON.stringify(expected)) problems.push(`${label} 7: shows ${JSON.stringify(got)}`);
          for (const problem of await page.evaluate(inPage)) problems.push(`${label} ${problem}`);
          // 6. After a fit with the small card, the selected box is not
          // under the card, no box is under the line of facts, and the head
          // of the frame is not cut (D331). The zoom of the fit stays for the
          // next positions, as it does for a reader.
          if (combo.sel !== null) {
            await page.click('#fit');
            await page.evaluate(() => new Promise((resolve) => { requestAnimationFrame(() => resolve()); }));
            for (const problem of await page.evaluate(afterFit)) problems.push(`${label} fit ${problem}`);
          }
          if (combo.legend) {
            await page.click('#facts .legend-button');
            for (const problem of await page.evaluate(inPage)) problems.push(`${label} legend ${problem}`);
            await page.click('#facts .legend-button');
          }
          // 7. A reload shows the same position (one ground and one window,
          // for each level and view, and the first selection of a level).
          if (reload && (combo.legend || combo.sel === impactSelections(data.levels.find((l) => l.open === combo.open), each)[0])) {
            await page.reload();
            await page.locator('#map .box').first().waitFor();
            const again = await shown(page);
            if (JSON.stringify(again) !== JSON.stringify(now)) problems.push(`${label} 7: after a reload ${JSON.stringify(again)}`);
          }
        }
        problems.push(...await watched.all());
        expect(problems.slice(0, 60), `${problems.length} problems`).toEqual([]);
      });
    }
  }
}
