// The measure of the first picture (12g, "The size and the speed"), for the
// page of a file and for the page of the local server.

const { expect } = require('@playwright/test');

// The most time of the first picture, in ms (D339).
const LIMIT = 300;

const median = (list) => [...list].sort((a, b) => a - b)[Math.floor(list.length / 2)];
const listed = (times) => times.map((time) => time.toFixed(1)).join(', ');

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
      const worked = performance.now();
      requestAnimationFrame(() => {
        window.__drawn = performance.now();
        window.__waited = window.__drawn - worked;
      });
    }
  }).observe(document, { childList: true, subtree: true });
}

// The time of the first picture of an address in a new page, so each run is a
// new page load (a second `goto` to the same address only moves to its
// `#`). With `slower`, Chromium runs the CPU that many times slower (CDP).
// With `extra`, the page works that part of its own time longer. `time`
// starts when the page is read; `firstByte` and `whole` start when the
// browser asks the server. `waited` is the last part of each: the picture is
// there, and the browser has no frame for it yet.
async function firstPicture(context, url, { slower, extra } = {}) {
  const page = await context.newPage();
  await page.addInitScript(watchFirstPicture, extra || 0);
  if (slower) {
    const cdp = await context.newCDPSession(page);
    await cdp.send('Emulation.setCPUThrottlingRate', { rate: slower });
  }
  await page.goto(url);
  await page.waitForFunction(() => window.__drawn !== undefined);
  const found = await page.evaluate(() => {
    const { requestStart, responseStart, responseEnd } = performance.getEntriesByType('navigation')[0];
    return { time: window.__drawn - responseEnd, firstByte: responseStart - requestStart, whole: window.__drawn - requestStart, waited: window.__waited, origin: performance.timeOrigin };
  });
  await page.close();
  return found;
}

const newLoads = (runs) => expect(new Set(runs.map((run) => run.origin)).size, 'each run is a new page load').toBe(runs.length);

module.exports = { LIMIT, firstPicture, median, listed, newLoads };
