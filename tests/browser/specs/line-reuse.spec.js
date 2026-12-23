// A change of view on the same level keeps the lines whose routes, arrow
// heads and titles stay the same. The new drawing keeps its marks and order.

const { test, expect } = require('@playwright/test');
const { pages, open, goTo, watch } = require('../support/page');

const LEVEL = 'open=dir:crates';
const SELECTED = `${LEVEL}&sel=crate:fleet-api`;

// Keep the nodes and a copy of their geometry before a change. Compare the
// nodes of the group and of its four permanent children after the change.
function lineState(save) {
  const lines = document.querySelector('#map > .lines');
  const groups = new Map([...lines.children].map((line) => {
    const nodes = [line, ...line.querySelectorAll('title, .hit, .path, .head')];
    const geometry = nodes.slice(1).map((node) => node.getAttribute('d') ?? node.textContent);
    return [JSON.stringify([line.dataset.from, line.dataset.to]), { nodes, geometry }];
  }));
  if (save) {
    window.__lines = groups;
    return;
  }
  const equal = [...groups].filter(([key, line]) => {
    const old = window.__lines.get(key);
    return old && line.geometry.every((value, at) => value === old.geometry[at]);
  });
  return {
    count: groups.size,
    equal: equal.length,
    retained: equal.filter(([key, line]) => line.nodes.every((node, at) => node === window.__lines.get(key).nodes[at])).length,
    markup: lines.innerHTML,
  };
}

// Draw the view from its address on a new load, with no motion or old nodes.
async function freshLines(page, file, hash) {
  await page.goto('about:blank');
  await open(page, file, hash);
  return page.locator('#map > .lines').evaluate((lines) => lines.innerHTML);
}

async function clickView(page, view) {
  await page.locator(`#views [data-view="${view}"]`).evaluate((tab) => tab.click());
}

test('a change of view keeps equal lines and draws the marks, signs and order of the new view', async ({ page }) => {
  const file = pages().fleet;
  const watched = await watch(page, file);
  await open(page, file, SELECTED);
  const fresh = await page.context().newPage();
  try {
    // Fleet has 140 lines of now. Twelve routes change, and two removed
    // lines show in Change. The selection marks lines in each view.
    for (const [view, count, equal] of [['change', 142, 128], ['impact', 140, 128], ['structure', 140, 140]]) {
      await page.evaluate(lineState, true);
      await clickView(page, view);
      const got = await page.evaluate(lineState, false);
      const hash = view === 'structure' ? SELECTED : `view=${view}&${SELECTED}`;
      expect(got.markup, view).toEqual(await freshLines(fresh, file, hash));
      expect(got.count, view).toBe(count);
      expect(got.equal, view).toBe(equal);
      expect.soft(got.retained, view).toBe(equal);
      await expect(page.locator('#map .box.selected')).toHaveAttribute('data-part', 'crate:fleet-api');
    }
    // Leave the folder and return. Its lines are a new drawing.
    await page.evaluate(lineState, true);
    await goTo(page, '');
    await goTo(page, SELECTED);
    const returned = await page.evaluate(lineState, false);
    expect(returned.markup).toEqual(await freshLines(fresh, file, SELECTED));
    expect(returned.equal).toBe(140);
    expect(returned.retained).toBe(0);
  } finally {
    await fresh.close();
  }
  expect(await watched.all()).toEqual([]);
});

test('an interrupted motion keeps equal lines and ends at the drawing of the jump', async ({ page }) => {
  const file = pages().fleet;
  const watched = await watch(page, file);
  await open(page, file, LEVEL);
  await page.emulateMedia({ reducedMotion: 'no-preference' });
  await page.evaluate(lineState, true);
  // Interrupt the motion at its first step, before the next frame.
  const moving = await page.evaluate(() => {
    document.querySelector('#views [data-view="change"]').click();
    const heads = document.querySelectorAll('#map .line .head[transform]').length;
    document.querySelector('#views [data-view="impact"]').click();
    return heads;
  });
  expect(moving).toBe(12);
  const fresh = await page.context().newPage();
  try {
    const markup = await freshLines(fresh, file, `view=impact&${LEVEL}`);
    await expect.poll(() => page.locator('#map > .lines').evaluate((lines) => lines.innerHTML)).toEqual(markup);
    const got = await page.evaluate(lineState, false);
    expect(got.equal).toBe(140);
    // These 128 routes did not change in either of the two view changes.
    expect(got.retained).toBeGreaterThanOrEqual(128);
  } finally {
    await fresh.close();
  }
  expect(await watched.all()).toEqual([]);
});
