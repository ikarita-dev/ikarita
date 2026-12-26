// The way of an address beside its card (35a, D1000): no lit part is under
// the card or out of the window, in the window of a laptop and in the size of
// the live map of the home page.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { test, expect } = require('@playwright/test');
const { pages, open, encode } = require('../support/page');

const WAYS = {
  cycles: ['/', '/login', '/invoices/[id]', '/repairs/new', 'GET /api/bikes'],
  join: ['/join', '/me', 'GET /api/far'],
  workshop: ['ANY /bikes', 'ANY /repairs/add', 'ANY /repairs/{id}/close'],
};
// The live map of the home page in a window of 1440 px.
const HOME = { width: 1200, height: 784 };

// The lit parts that the card or an edge of the stage hides.
function hidden() {
  const [stage, card, facts] = ['#stage', '.card', '.facts'].map((own) => document.querySelector(own).getBoundingClientRect());
  return [...document.querySelectorAll('#map .box.on-way:not(.open-folder), #map .line.on-way, #map .line-word.on-way, #map .request:not(.off-way)')]
    .filter((node) => getComputedStyle(node).display !== 'none')
    .filter((node) => {
      const r = (node.querySelector('.shape, .path') || node).getBoundingClientRect();
      return r.left < stage.left - 1 || r.right > card.left + 1 || r.top < stage.top - 1 || r.bottom > facts.top + 1;
    }).map((node) => node.dataset.part || node.dataset.to || 'request');
}

const percent = async (at) => parseInt(await at.locator('#percent').textContent(), 10);

test('no lit part is under the card at 1440 x 900', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  for (const [name, labels] of Object.entries(WAYS)) {
    for (const label of labels) {
      await open(page, pages()[name], `follow=${encode(label)}`);
      expect(await page.evaluate(hidden), `${name} ${label}`).toEqual([]);
      expect(await percent(page), `${name} ${label}`).toBeGreaterThanOrEqual(75);
    }
  }
});

test('no lit part is under the card in the live map of the home page', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const folder = fs.mkdtempSync(path.join(os.tmpdir(), 'home-size-'));
  try {
    const file = path.join(folder, 'home.html');
    for (const [name, labels] of Object.entries(WAYS)) {
      for (const label of labels) {
        const at = `${pathToFileURL(pages()[name]).href}#follow=${encode(label)}`;
        fs.writeFileSync(file, `<iframe name="bare-map" src="${at}" style="border:0;width:${HOME.width}px;height:${HOME.height}px"></iframe>`);
        await page.goto(pathToFileURL(file).href);
        const map = page.frameLocator('iframe');
        await expect(map.locator('.card .way-step').first()).toBeVisible();
        expect(await map.locator('#map').evaluate(hidden), `${name} ${label}`).toEqual([]);
      }
    }
    // The way of the example of the home page has the room for 75 %.
    fs.writeFileSync(file, `<iframe name="bare-map" src="${pathToFileURL(pages().cycles).href}#follow=${encode('/invoices/[id]')}" style="border:0;width:${HOME.width}px;height:${HOME.height}px"></iframe>`);
    await page.goto(pathToFileURL(file).href);
    await expect(page.frameLocator('iframe').locator('.card .way-step').first()).toBeVisible();
    expect(await percent(page.frameLocator('iframe'))).toBeGreaterThanOrEqual(75);
  } finally {
    fs.rmSync(folder, { recursive: true, force: true });
  }
});
