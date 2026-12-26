// The motion between two views (12b, "The motion"; D292): the boxes, the
// frame, the lines and the fit move in 0.2 s, and end exactly at the
// places of the jump; with `prefers-reduced-motion: reduce` they jump.

const { test, expect } = require('@playwright/test');
const { pages, fileUrl, watch } = require('../support/page');

// The folder `crates/` of example-shop: its change view has a removed
// crate, so the boxes under it move (D271).
const HASH = 'open=dir:crates';

// The drawing as attributes: each box, each line, the frame and the fit.
function drawing() {
  const svg = document.getElementById('map');
  // WebKit can leave an empty style after the motion: the same as none.
  const styleOf = (node) => node.getAttribute('style') || null;
  const attributes = (node, names) => names.map((name) => node.getAttribute(name));
  return {
    view: svg.getAttribute('viewBox'),
    frame: attributes(svg.querySelector('.frame'), ['x', 'y', 'width', 'height']),
    boxes: [...svg.querySelectorAll('.boxes > .box')].map((box) => [box.dataset.part, box.getAttribute('transform'), styleOf(box)]),
    lines: [...svg.querySelectorAll('.lines > .line')].map((line) => [
      line.dataset.from, line.dataset.to,
      ...[...line.querySelectorAll('.path, .head, .sign')].map((node) => [node.getAttribute('d'), node.getAttribute('transform'), styleOf(node)]),
    ]),
  };
}

// Opens the picture with or without motion, and counts each change of a
// `transform` of a box from then on.
async function openPicture(page, motion) {
  await page.emulateMedia({ reducedMotion: motion ? 'no-preference' : 'reduce' });
  await page.goto(`${fileUrl(pages().shop)}#${HASH}`);
  await page.locator('#map .box').first().waitFor();
  await page.evaluate(() => {
    window.__moves = 0;
    new MutationObserver((records) => {
      window.__moves += records.filter((record) => record.target.classList.contains('box')).length;
    }).observe(document.getElementById('map'), { attributes: true, attributeFilter: ['transform'], subtree: true });
  });
}

// Goes to a view and gives the drawing at the end, the time to the end of
// the motion, and the number of changes of a box on the way.
async function toView(page, view) {
  await page.evaluate(() => { window.__moves = 0; });
  const start = await page.evaluate((name) => {
    const time = performance.now();
    document.querySelector(`#views [data-view="${name}"]`).click();
    return time;
  }, view);
  // The end: the drawing does not change for 3 frames in a row.
  const end = await page.evaluate(() => new Promise((resolve) => {
    let last = null;
    let same = 0;
    const step = () => {
      const now = document.getElementById('map').innerHTML;
      same = now === last ? same + 1 : 0;
      last = now;
      if (same >= 3) resolve(performance.now());
      else requestAnimationFrame(step);
    };
    requestAnimationFrame(step);
  }));
  return { drawn: await page.evaluate(drawing), time: end - start, moves: await page.evaluate(() => window.__moves) };
}

test('the motion ends exactly where the jump ends, in each direction, in a short time', async ({ page, browser }) => {
  const watched = await watch(page, pages().shop);
  await openPicture(page, true);
  const jumpPage = await browser.newPage({ viewport: page.viewportSize() });
  await openPicture(jumpPage, false);
  for (const view of ['change', 'structure', 'impact', 'change']) {
    const moved = await toView(page, view);
    const jumped = await toView(jumpPage, view);
    expect(moved.drawn, view).toEqual(jumped.drawn);
    // The 0.2 s of the motion, the frames to see its end, and some slack.
    expect(moved.time, view).toBeLessThan(600);
    if (view !== 'impact') expect(moved.moves, `${view}: the boxes move on the way`).toBeGreaterThan(2);
  }
  await jumpPage.close();
  expect(await watched.all()).toEqual([]);
});

test('with reduced motion the boxes jump', async ({ page }) => {
  await openPicture(page, false);
  for (const view of ['change', 'structure']) {
    const jumped = await toView(page, view);
    // The new drawing sets each box once; no box passes a place between.
    const boxes = await page.locator('#map .boxes > .box').count();
    expect(jumped.moves, view).toBeLessThanOrEqual(boxes);
  }
});

// The fit can give a place such as -4e-14. Read as -4 and -14, it gave the
// picture a width below 0, and the page never answered again.
test('a very small number in the place of the picture does not stop the page', async ({ page }) => {
  await openPicture(page, true);
  await page.evaluate(() => {
    const svg = document.getElementById('map');
    const [x, , width, height] = svg.getAttribute('viewBox').split(' ');
    svg.setAttribute('viewBox', `${x} -4e-14 ${width} ${height}`);
  });
  await toView(page, 'change');
  await expect(page.locator('#views [data-view="change"]')).toHaveAttribute('aria-selected', 'true');
  expect(await page.evaluate(() => document.getElementById('map').getAttribute('viewBox'))).not.toContain('NaN');
});
