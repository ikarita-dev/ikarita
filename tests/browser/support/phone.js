// The pages with the layout of a narrow screen (12h): an example map in the
// view of this build, at an address as on the share service, because a page
// in a file has no such layout.

const fs = require('node:fs');
const path = require('node:path');
const { NAME } = require('./repo');
const { service } = require('./site');
const { VERSION } = require('./service');
const { mapOf } = require('./examples');

const TYPES = { '.js': 'text/javascript', '.css': 'text/css', '.html': 'text/html' };
const ORIGIN = 'http://phone.test';

// Opens the map of an example and gives the paths that the page asked for.
// `lost` names files that do not come.
async function openPhone(page, name, { hash = '', lost = [], data = mapOf(name) } = {}) {
  const view = path.join(service().assets, 'v', VERSION);
  const asked = [];
  await page.route(`${ORIGIN}/**`, (route) => {
    const file = path.basename(new URL(route.request().url()).pathname);
    asked.push(file);
    if (lost.includes(file)) return route.abort();
    if (file.includes('.')) return route.fulfill({ path: path.join(view, file), contentType: TYPES[path.extname(file)] });
    const block = `<script type="application/json" id="${NAME}-data">${JSON.stringify(data).replaceAll('<', '\\u003c')}</script>`;
    const html = fs.readFileSync(path.join(view, 'view.html'), 'utf8');
    return route.fulfill({ body: html.replace(/<script src="[^"]*view\.js">/, (tag) => `${block}\n${tag}`), contentType: TYPES['.html'] });
  });
  await page.goto(`${ORIGIN}/${name}${hash && `#${hash}`}`);
  await page.locator('#map .box').first().waitFor();
  return asked;
}

const ready = (page) => page.waitForFunction(() => document.documentElement.matches('.phone-ready') && getComputedStyle(document.querySelector('.map')).visibility === 'visible');

// The rectangle of what an expression finds, in px of the window.
const rect = (page, selector) => page.locator(selector).first().evaluate((node) => {
  const { left, top, right, bottom, width, height } = node.getBoundingClientRect();
  return { left, top, right, bottom, width, height };
});

// Moves the picture so that the middle of a box is at a point.
async function bring(page, selector, x, y) {
  const at = await rect(page, selector);
  await page.locator('#stage').evaluate((stage, [deltaX, deltaY]) => {
    stage.dispatchEvent(new WheelEvent('wheel', { bubbles: true, cancelable: true, deltaX, deltaY }));
  }, [(at.left + at.right) / 2 - x, (at.top + at.bottom) / 2 - y]);
}

const boxOf = (part) => `#map .box[data-part=${JSON.stringify(part)}]`;

module.exports = { openPhone, ready, rect, bring, boxOf };
