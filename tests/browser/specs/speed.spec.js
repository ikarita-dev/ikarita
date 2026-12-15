// The speed of the page (12g, "The size and the speed"): in Chromium, the
// first picture of `example-fleet` shows in less than 300 ms, and a change
// of the view, of the level or of the selected part draws again in less
// than 100 ms; each the median of 5 runs. 16b runs it in the job `browser`
// on Linux; on another computer it runs the same.

const { test, expect } = require('@playwright/test');
const { pages, fileUrl } = require('../support/page');

const RUNS = 5;

const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];

test.skip(({ browserName }) => browserName !== 'chromium', 'The speed is measured with Chromium (12g).');

test('the first picture of example-fleet shows in less than 300 ms', async ({ page }) => {
  // The page draws in its main script, at the end of the body, so before
  // the event DOMContentLoaded; the measure starts when the file is read
  // (`responseEnd` of the navigation) and ends at the first frame after
  // the first SVG of the level is in the page.
  await page.addInitScript(() => {
    new MutationObserver((records, observer) => {
      const map = document.getElementById('map');
      if (map && map.querySelector('.box')) {
        observer.disconnect();
        requestAnimationFrame(() => { window.__drawn = performance.now(); });
      }
    }).observe(document, { childList: true, subtree: true });
  });
  const times = [];
  for (let run = 0; run < RUNS; run += 1) {
    await page.goto(`${fileUrl(pages().fleet)}#`);
    await page.waitForFunction(() => window.__drawn !== undefined);
    times.push(await page.evaluate(() => window.__drawn - performance.getEntriesByType('navigation')[0].responseEnd));
  }
  console.log(`first picture: median ${median(times).toFixed(1)} ms of ${times.map((t) => t.toFixed(1)).join(', ')}`);
  expect(median(times), `the runs took ${times.map((t) => t.toFixed(1)).join(', ')} ms`).toBeLessThan(300);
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
