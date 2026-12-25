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

const { test, expect } = require('@playwright/test');
const { pages, fileUrl } = require('../support/page');

const RUNS = 5;

// The most time of the first picture, in ms (D339).
const LIMIT = 300;

// How many times slower the CPU runs. Another rate stands for another
// machine: the result must be the same (`SPEED_TEST_CPU=8`).
const SLOWER = Number(process.env.SPEED_TEST_CPU || 4);

// The time of the reference page on the normal machine, in ms: a slow
// runner of GitHub with the CPU 4 times slower. The page took 227, 249 and
// 287 ms there in December 2026, and the reference page takes about 3 %
// more than that page (D712).
const REFERENCE = 260;

// The runs of each page that the test compares.
const COMPARED = 9;

const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

test.skip(({ browserName }) => browserName !== 'chromium', 'The speed is measured with Chromium (12g).');

// The page draws in its main script, at the end of the body, so before
// the event DOMContentLoaded; the measure starts when the file is read
// (`responseEnd` of the navigation) and ends at the first frame after the
// first SVG of the level is in the page. `extra` keeps the page at work for
// that part of the time that it took until then.
function watchFirstPicture(extra) {
  new MutationObserver((records, observer) => {
    const map = document.getElementById('map');
    if (map && map.querySelector('.box')) {
      observer.disconnect();
      const drawn = performance.now();
      const end = drawn + extra * (drawn - performance.getEntriesByType('navigation')[0].responseEnd);
      while (performance.now() < end);
      requestAnimationFrame(() => { window.__drawn = performance.now(); });
    }
  }).observe(document, { childList: true, subtree: true });
}

// The time of the first picture of a file in a new page, so each run is a
// new page load (a second `goto` to the same address only moves to its
// `#`). With `slower`, Chromium runs the CPU that many times slower (CDP).
// With `extra`, the page works that part of its own time longer.
async function firstPicture(context, file, { slower, extra } = {}) {
  const page = await context.newPage();
  await page.addInitScript(watchFirstPicture, extra || 0);
  if (slower) {
    const cdp = await context.newCDPSession(page);
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: slower });
  }
  await page.goto(`${fileUrl(file)}#`);
  await page.waitForFunction(() => window.__drawn !== undefined);
  const [time, origin] = await page.evaluate(() => [
    window.__drawn - performance.getEntriesByType('navigation')[0].responseEnd,
    performance.timeOrigin,
  ]);
  await page.close();
  return { time, origin };
}

const newLoads = (runs) => expect(new Set(runs.map((run) => run.origin)).size, 'each run is a new page load').toBe(runs.length);
const listed = (times) => times.map((time) => time.toFixed(1)).join(', ');

test('the first picture of example-fleet shows in less than 300 ms', async ({ context }) => {
  const runs = [];
  for (let run = 0; run < RUNS; run += 1) runs.push(await firstPicture(context, pages().fleet));
  newLoads(runs);
  const times = runs.map((run) => run.time);
  console.log(`first picture: median ${median(times).toFixed(1)} ms of ${listed(times)}`);
  expect(median(times), `the runs took ${listed(times)} ms`).toBeLessThan(LIMIT);
});

// The first picture of a page as the normal machine shows it: the reference
// page takes `REFERENCE` ms there, so the time is the ratio of the page to
// the reference page, times `REFERENCE`. The two load one after the other,
// so a machine that is slow, or slow for a moment, changes both.
const onNormalMachine = (times, references) => median(times.map((time, run) => time / references[run])) * REFERENCE;

test(`the first picture of example-fleet shows in less than 300 ms with the CPU ${SLOWER} times slower`, async ({ context }) => {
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
      runs[kind].push(await firstPicture(context, file, { slower: SLOWER, ...how }));
    }
  }
  newLoads(Object.values(runs).flat());
  const times = Object.fromEntries(Object.entries(runs).map(([kind, list]) => [kind, list.map((run) => run.time)]));
  const real = onNormalMachine(times.page, times.reference);
  const slow = onNormalMachine(times.slow, times.reference);
  for (const [kind, list] of Object.entries(times)) {
    console.log(`first picture with the CPU ${SLOWER} times slower, ${kind}: median ${median(list).toFixed(1)} ms of ${listed(list)}`);
  }
  console.log(`first picture on the normal machine: ${real.toFixed(0)} ms; 40 % slower: ${slow.toFixed(0)} ms`);
  expect(real, `the page took ${listed(times.page)} ms, the reference page ${listed(times.reference)} ms`).toBeLessThan(LIMIT);
  // The test finds a slower page: the same page fails when it works 40 %
  // longer on purpose.
  expect(slow, 'a page 40 % slower is over the limit').toBeGreaterThan(LIMIT);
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
