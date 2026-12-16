// A page with the map in a frame (12b, "The map in a frame"; 12f, "The
// address and the history"): the browser of the test serves an outer page
// and a page of the map from one made-up origin, so that the frame has the
// same origin as the page around it, as on a site that shows its own map.
// Nothing goes to the network: each other request is aborted. (Firefox
// refuses a routed navigation in the offline mode of the tests, so the
// spec of the frame turns that mode off.)

const fs = require('node:fs');

// A site name of its own for each call. Firefox keeps the page zoom by the
// host name, for each context of the same browser: with one name for all,
// the zoom that Ctrl and the wheel change in one test (Firefox on Linux)
// is the zoom of the next test, and its points are then in other places
// (issue 06). The number of the process keeps the workers apart.
let sites = 0;
function siteOrigin() {
  sites += 1;
  return `http://frame-${process.pid}-${sites}.test`;
}

// The outer page: a band of `above` px, the frame of the map (1100 × 600),
// and a band of 1500 px under it.
function outerPage(origin, above) {
  return `<!doctype html><html><head><meta charset="utf-8"><title>outer</title></head>
<body style="margin:0"><div id="above" style="height:${above}px">A page around the map.</div>
<iframe id="frame" src="${origin}/map.html" width="1100" height="600" style="display:block;border:0"></iframe>
<div style="height:1500px"></div></body></html>`;
}

// Serves the outer page and the map page `file`; opens the outer page and
// waits for the boxes in the frame. Gives the frame.
async function openFramed(page, file, above = 1500) {
  const origin = siteOrigin();
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.route('**', (route) => route.abort());
  await page.route(`${origin}/**`, (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path === '/outer.html') return route.fulfill({ contentType: 'text/html', body: outerPage(origin, above) });
    if (path === '/map.html') return route.fulfill({ contentType: 'text/html', body: fs.readFileSync(file, 'utf8') });
    return route.fulfill({ status: 404, body: '' });
  });
  await page.goto(`${origin}/outer.html`);
  const frame = page.frameLocator('#frame');
  await frame.locator('#map .box').first().waitFor();
  return frame;
}

// The scroll position of the outer page, after two frames of the browser.
async function outerScroll(page) {
  return page.evaluate(() => new Promise((resolve) => {
    requestAnimationFrame(() => requestAnimationFrame(() => resolve(window.scrollY)));
  }));
}

module.exports = { openFramed, outerScroll };
