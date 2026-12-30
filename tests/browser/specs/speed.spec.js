// The speed of the page (12g, "The size and the speed"): in Chromium, the
// first picture of `example-fleet` shows in less than 300 ms, also with
// the CPU 4 times slower, and a change of the view, of the level or of the
// selected part draws again in less than 100 ms. Each run of the first
// picture is a new page load (D339). 16b runs it in the job `browser` on
// Linux; on another computer it runs the same.
//
// With the slower CPU, the time is near the limit, and one runner of
// GitHub is two times faster than another one. So that test measures the
// page against a fixed reference page on the same machine, and not against
// the clock (D712).

const { test, expect } = require('../support/test');
const { pages, fileUrl } = require('../support/page');
const { LIMIT, firstPicture, median, listed, newLoads } = require('../support/speed');
const { TRIES, quiet, onNormalMachine, judge } = require('../support/speed-rule');

const RUNS = 5;

// How many times slower the CPU runs. Another rate stands for another
// machine: the result must be the same (`SPEED_TEST_CPU=8`).
const SLOWER = Number(process.env.SPEED_TEST_CPU || 4);

// The loads of each page that the test compares.
const COMPARED = 21;

test.skip(({ browserName }) => browserName !== 'chromium', 'The speed is measured with Chromium (12g).');

test('the first picture of example-fleet shows in less than 300 ms', async ({ context }) => {
  const runs = [];
  for (let run = 0; run < RUNS; run += 1) runs.push(await firstPicture(context, `${fileUrl(pages().fleet)}#`));
  newLoads(runs);
  const times = runs.map((run) => run.time);
  console.log(`first picture: median ${median(times).toFixed(1)} ms of ${listed(times)}`);
  expect(median(times), `the runs took ${listed(times)} ms`).toBeLessThan(LIMIT);
});

// One measurement: the page, and the same page with 40 % more work.
async function measure(context) {
  const kinds = [
    ['reference', pages().reference, {}],
    ['page', pages().fleet, {}],
    ['slow', pages().fleet, { extra: 0.4 }],
  ];
  const runs = { reference: [], page: [], slow: [] };
  // Each kind is the first one in turn, so no kind has the best place.
  for (let run = 0; run < COMPARED; run += 1) {
    for (let at = 0; at < kinds.length; at += 1) {
      const [kind, file, how] = kinds[(run + at) % kinds.length];
      runs[kind].push(await firstPicture(context, `${fileUrl(file)}#`, { slower: SLOWER, ...how }));
    }
  }
  newLoads(Object.values(runs).flat());
  const times = {};
  for (const [kind, list] of Object.entries(runs)) {
    times[kind] = list.map((run) => run.time);
    console.log(`first picture with the CPU ${SLOWER} times slower, ${kind}: fastest third ${quiet(times[kind]).toFixed(1)} ms, median ${median(times[kind]).toFixed(1)} ms of ${listed(times[kind])}; of it, the wait for a frame ${listed(list.map((run) => run.waited))}`);
  }
  return onNormalMachine(times);
}

test(`the first picture of example-fleet shows in less than 300 ms with the CPU ${SLOWER} times slower`, async ({ context }) => {
  test.setTimeout(TRIES * 60_000);
  await judge(() => measure(context));
});

// A question about a size makes the browser lay out the page at once. Before
// the boxes are there, that is work for nothing, and the next one is again
// for the complete page (12g).
test('the script asks for no size before the boxes of the first picture are there', async ({ page }) => {
  await page.addInitScript(() => {
    window.__early = [];
    const note = (name) => { if (!document.querySelector('#map .box')) window.__early.push(name); };
    for (const [type, name] of [[Element, 'clientWidth'], [Element, 'clientHeight'], [HTMLElement, 'offsetWidth'], [HTMLElement, 'offsetHeight'], [HTMLElement, 'offsetTop'], [HTMLElement, 'offsetLeft']]) {
      const { get } = Object.getOwnPropertyDescriptor(type.prototype, name);
      Object.defineProperty(type.prototype, name, { get() { note(name); return get.call(this); } });
    }
    const rect = Element.prototype.getBoundingClientRect;
    Element.prototype.getBoundingClientRect = function box() { note('getBoundingClientRect'); return rect.call(this); };
  });
  for (const start of ['#', '#view=change']) {
    await page.goto('about:blank');
    await page.goto(`${fileUrl(pages().fleet)}${start}`);
    await page.locator('#map .box').first().waitFor();
    expect(await page.evaluate(() => window.__early), `the start at ${start}`).toEqual([]);
  }
});

// The time from a click to the first frame after it.
function clickTime(selector) {
  return new Promise((resolve) => {
    const start = performance.now();
    document.querySelector(selector).click();
    requestAnimationFrame(() => resolve(performance.now() - start));
  });
}

test('a change of the view, the level or the selected part draws in less than 100 ms', async ({ page }) => {
  await page.goto(`${fileUrl(pages().fleet)}#`);
  await page.locator('#map .box').first().waitFor();
  const measure = async (selectors) => {
    const times = [];
    for (let run = 0; run < RUNS; run += 1) {
      for (const selector of selectors) times.push(await page.evaluate(clickTime, selector));
    }
    return times;
  };
  const views = await measure(['#views [data-view="change"]', '#views [data-view="impact"]', '#views [data-view="structure"]']);
  const levels = await measure(['#map .box .inside', '#home']);
  const boxes = await page.evaluate(() => [...document.querySelectorAll('#map .box')].slice(0, 2).map((box) => box.dataset.part));
  const selected = await measure(boxes.map((part) => `#map .box[data-part="${part}"] .label`));
  for (const [what, times] of [['view', views], ['level', levels], ['selected part', selected]]) {
    console.log(`a change of the ${what}: median ${median(times).toFixed(1)} ms`);
    expect(median(times), `a change of the ${what} took ${times.map((t) => t.toFixed(1)).join(', ')} ms`).toBeLessThan(100);
  }
});
