// The layout for a phone and a narrow window (12h, "The limits and the
// tests"): when it loads, its places, the panel and the list.

const fs = require('node:fs');
const { test, expect } = require('../support/test');
const { service } = require('../support/site');
const { EXAMPLES, mapOf } = require('../support/examples');
const { pages, fileUrl, pace, snapshot } = require('../support/page');
const { reading } = require('../support/reading');
const { openPhone, ready, rect, bring, boxOf } = require('../support/phone');

const SIZES = [[360, 740], [390, 844], [768, 1024], [740, 360], [844, 390], [1000, 768]];
const PHONE = { viewport: { width: 390, height: 844 }, hasTouch: true };
const CAMPFIRE = 'once-campfire';
const CONTROLLERS = 'ruby-folder:app/controllers';
const LAYOUT = ['phone.css', 'phone.js'];

test.use({ offline: false });

const card = '#stage > .card';
const close = (page) => page.locator('.card-buttons > :last-child');
const position = (page) => page.evaluate(() => window.location.hash);
const viewBox = (page) => page.locator('#map').getAttribute('viewBox');
const percent = async (page) => Number((await page.locator('#percent').textContent()).slice(0, -1));
const wide = (page) => page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);

// The first box of the picture, and the first one that says something about the
// app: the box beside it, or on docs-rs the next program below it (12h).
const STARTS = {
  'docs-rs': ['crate:docs_rs_web', 'crate:docs_rs_admin'],
  'laravel-io': ['route-file:routes', 'php-folder:app/Http/Controllers'],
  miniflux: ['dir:internal/http', 'go-package:internal/ui'],
  'once-campfire': ['route-file:config/routes.rb', CONTROLLERS],
  'saas-starter': ['js-file:middleware.ts', 'js-folder:app/(dashboard)'],
};
for (const [width, height] of [[360, 740], [390, 844]]) {
  test.describe(`the start at ${width} px`, () => {
    test.use({ viewport: { width, height }, hasTouch: true });
    for (const name of EXAMPLES) {
      test(`${name} shows its first box and a box that says something about the app`, async ({ page }) => {
        await openPhone(page, name);
        await ready(page);
        const [first, next] = await Promise.all(STARTS[name].map((part) => rect(page, `${boxOf(part)} .shape`)));
        const shown = ({ left, right }) => Math.min(right, width) - Math.max(left, 0);
        expect(shown(first)).toBeGreaterThanOrEqual(48 * width / 460 - 1);
        // The name of the next box shows: a third of it beside a complete
        // first box, else 60 %.
        const isWhole = shown(first) > first.width - 1;
        expect(shown(next) / next.width).toBeGreaterThan(isWhole ? 0.33 : 0.59);
        for (const box of [first, next]) expect(box.bottom).toBeLessThan(height - 52);
      });
    }
  });
}

test.describe('when it loads', () => {
  test('a computer asks for no file of it, and a window that becomes narrow gets it and gives it back', async ({ page }) => {
    const asked = await openPhone(page, CAMPFIRE, { hash: `sel=${encodeURIComponent(CONTROLLERS)}` });
    await expect(page.locator('.card-label')).toHaveText('controllers');
    await page.waitForLoadState('networkidle');
    expect(asked.filter((file) => LAYOUT.includes(file))).toEqual([]);
    const look = () => page.evaluate((nodes) => [document.querySelector('#map').getAttribute('viewBox'), ...nodes.map((node) => {
      const { left, top, width, height } = document.querySelector(node).getBoundingClientRect();
      return [left, top, width, height].join(' ');
    }), document.querySelector('.bar').textContent, document.querySelector('#parts').getAttribute('aria-pressed')], ['.bar', '.path', '.views', '.share', '#aside', '#stage', '#facts', '#size', '.card', '.card-head', '.card-buttons']);
    const before = await look();
    const address = await position(page);
    await page.setViewportSize({ width: 390, height: 844 });
    await ready(page);
    expect(asked.filter((file) => LAYOUT.includes(file)).sort()).toEqual(LAYOUT);
    await expect(page.locator('#aside')).toBeHidden();
    await expect(page.locator('.card-label')).toHaveText('controllers');
    expect(await position(page)).toBe(address);
    await page.setViewportSize({ width: 1440, height: 900 });
    await expect(page.locator('#aside')).toBeVisible();
    await expect.poll(look).toEqual(before);
    expect(await position(page)).toBe(address);
    // The second time it asks for nothing.
    await page.setViewportSize({ width: 390, height: 844 });
    await expect(page.locator('#aside')).toBeHidden();
    expect(asked.filter((file) => LAYOUT.includes(file))).toHaveLength(2);
  });

  for (const lost of LAYOUT) {
    test(`without ${lost} the page keeps the layout of a computer`, async ({ page }) => {
      await page.setViewportSize(PHONE.viewport);
      await openPhone(page, CAMPFIRE, { lost: [lost] });
      await expect(page.locator('#map')).toBeVisible();
      await expect.poll(() => page.evaluate(() => document.querySelectorAll('link[href*="phone"]').length)).toBe(0);
      await expect.poll(() => page.evaluate(() => document.body.scrollWidth)).toBe(1024);
      await expect(page.locator('#ground')).toBeVisible();
    });
  }

  test('a page in a file and a page in a frame keep the layout of a computer', async ({ page }) => {
    await page.setViewportSize(PHONE.viewport);
    await page.goto(fileUrl(pages().shop));
    await expect(page.locator('#map .box').first()).toBeVisible();
    expect(await page.evaluate(() => document.body.scrollWidth)).toBe(1024);
    expect(fs.readFileSync(pages().shop, 'utf8')).not.toContain('phone.js');
    const asked = [];
    page.on('request', (request) => asked.push(request.url().split('/').pop()));
    await page.setViewportSize({ width: 1100, height: 800 });
    await page.goto(`${service().origin}/`, { waitUntil: 'networkidle' });
    await expect(page.frameLocator('.frame iframe').locator('#map .box').first()).toBeAttached();
    expect(asked).toContain('view.js');
    expect(asked.filter((file) => LAYOUT.includes(file))).toEqual([]);
  });

  test('the live map of the site has it, with the content policy of the service', async ({ page }) => {
    const problems = [];
    page.on('console', (message) => problems.push(message.text()));
    await page.setViewportSize(PHONE.viewport);
    await page.goto(`${service().origin}/example`);
    await ready(page);
    expect(await wide(page)).toBe(0);
    await expect(page.locator('#aside')).toBeHidden();
    expect(problems).toEqual([]);
  });

  test('the page of the local server has it', async ({ page }) => {
    await page.setViewportSize(PHONE.viewport);
    await reading(page, { 'package.json': '{ "name": "shop", "main": "index.js" }\n', 'index.js': 'console.log(1);\n', 'README.md': '# Shop\n' }, async ({ server }) => {
      await page.goto(server.url);
      await ready(page);
      expect(await wide(page)).toBe(0);
      // The text of a file has the complete window (34a).
      await page.locator('#parts').click();
      await page.locator('.row', { hasText: 'README.md' }).click();
      await expect(page.locator('.read')).toBeVisible();
      const at = await rect(page, '.read');
      expect([at.left, at.top, at.width, at.height]).toEqual([0, 0, 390, 844]);
    }, { allow: /.*/ });
  });

  test('nothing jumps: the first picture that shows has its place', async ({ page }) => {
    await page.setViewportSize(PHONE.viewport);
    await page.addInitScript(() => {
      window.seen = [];
      const look = () => {
        const map = document.querySelector('.map');
        const stage = document.querySelector('.stage');
        if (map && getComputedStyle(map).visibility === 'visible') window.seen.push(`${map.getAttribute('viewBox')} ${stage.getBoundingClientRect().top}`);
        requestAnimationFrame(look);
      };
      requestAnimationFrame(look);
    });
    await openPhone(page, CAMPFIRE);
    await ready(page);
    await page.waitForTimeout(400);
    expect(await page.evaluate(() => [...new Set(window.seen)].length)).toBe(1);
  });
});

for (const [width, height] of SIZES) {
  test.describe(`${width} × ${height}`, () => {
    test.use({ viewport: { width, height }, hasTouch: true });

    test('the bar, the list and the picture are inside the screen, with controls of 44 px', async ({ page }) => {
      await openPhone(page, CAMPFIRE);
      await ready(page);
      const low = () => page.evaluate(() => [...document.querySelectorAll('button, .row, .crumb, .card a, summary')].filter((node) => {
        const { width: w, height: h, left, right } = node.getBoundingClientRect();
        return w > 0 && !node.closest('#map') && (h < 43.5 || left < -0.5 || right > window.innerWidth + 0.5);
      }).map((node) => node.outerHTML.slice(0, 120)));
      expect(await wide(page)).toBe(0);
      expect(await low()).toEqual([]);
      await expect(page.locator('#note')).toContainText('Tap a box to see what it does. Drag to see more.');
      await expect(page.locator('#ground')).toBeHidden();
      // 85 %, or the width divided by 460.
      expect(await percent(page)).toBe(Math.round(Math.min(0.85, width / 460) * 100));
      await page.locator('#parts').tap();
      await expect(page.locator('#parts')).toHaveText('Close');
      await expect(page.locator('#ground')).toBeVisible();
      expect(await low()).toEqual([]);
      const [list, ground] = [await rect(page, '#aside'), await rect(page, '#ground')];
      expect([list.left, list.width, ground.bottom]).toEqual([0, width, height]);
      expect(list.bottom).toBeLessThanOrEqual(ground.top);
      await page.locator('#ground [data-ground=paper]').tap();
      await expect(page.locator('html')).toHaveAttribute('data-ground', 'paper');
      await page.locator('#parts').tap();
      await expect(page.locator('#aside')).toBeHidden();
      await expect(page.locator('#parts')).toHaveText('Parts');
    });

    // One part of each kind of card in the pictures of the five maps: the
    // box is first low on the map, where the panel comes.
    for (const name of EXAMPLES) {
      test(`after a tap the panel is inside the screen and the box is visible, for each kind of card of ${name}`, async ({ page }) => {
        test.setTimeout(150_000);
        const data = mapOf(name);
        await openPhone(page, name);
        await ready(page);
        const word = new Map(data.now.parts.map((part) => [part.name, `${part.role} ${part.word}`]));
        const seen = new Set();
        // The pictures that hold the first two parts of each kind.
        const kinds = new Map();
        for (const part of data.now.parts) kinds.set(word.get(part.name), [...(kinds.get(word.get(part.name)) || []), part.parent].slice(0, 2));
        const shown = new Set(data.levels.map((level) => level.open));
        for (const open of new Set([data.homeOpen, ...[...kinds.values()].flat()].filter((name) => name && shown.has(name)))) {
          await pace(page);
          await page.evaluate((text) => { window.location.hash = text; }, `open=${encodeURIComponent(open)}`);
          await expect(page.locator('#map .open-part').last()).toHaveAttribute('data-part', open);
          for (const part of await page.locator('#map .box:not(.path-box, .open-folder)').evaluateAll((all) => all.map((box) => box.dataset.part))) {
            const kind = word.get(part) || part.split(':')[0];
            if (seen.has(kind)) continue;
            const box = page.locator(`${boxOf(part)}:not(.path-box, .open-folder)`).first();
            seen.add(kind);
            const stage = await rect(page, '#stage');
            await bring(page, `${boxOf(part)}:not(.path-box, .open-folder)`, width / 2, stage.top + stage.height * 0.7);
            const at = await box.locator('.shape').first().boundingBox();
            await page.touchscreen.tap(Math.max(at.x, 0) + Math.min(at.width, width) / 2, at.y + 12);
            await expect(page.locator(card), kind).toBeVisible();
            await expect(page.locator('#map .box.selected'), kind).toHaveAttribute('data-part', part);
            const panel = await rect(page, card);
            expect(panel.left >= 0 && panel.right <= width + 0.5 && panel.bottom <= height + 0.5 && panel.top >= stage.top - 60, `${kind}: ${JSON.stringify(panel)}`).toBe(true);
            const own = await rect(page, `#map .box.selected .shape`);
            const right = panel.left > 0 ? panel.left : width;
            const bottom = panel.left > 0 ? height : panel.top;
            const top = (await rect(page, '#stage')).top;
            // A box larger than the free place shows its start.
            expect(own.left, `${kind}: left`).toBeGreaterThanOrEqual(-0.5);
            expect(own.top, `${kind}: top`).toBeGreaterThanOrEqual(top - 0.5);
            if (own.width < right - 40) expect(own.right, `${kind}: right`).toBeLessThanOrEqual(right + 0.5);
            if (own.height < bottom - top - 40) expect(own.bottom, `${kind}: bottom`).toBeLessThanOrEqual(bottom + 0.5);
            await close(page).tap();
            await expect(page.locator(card)).toBeHidden();
          }
        }
        expect(seen.size).toBeGreaterThan(2);
      });
    }
  });
}

test.describe('the panel, the list and the position', () => {
  test.use(PHONE);

  test('the panel can have the complete map, and its × closes it', async ({ page }) => {
    await openPhone(page, CAMPFIRE, { hash: `sel=${encodeURIComponent(CONTROLLERS)}` });
    await ready(page);
    const small = await rect(page, card);
    await page.locator('.card-size:not(.card-fold)').tap();
    const [large, stage] = [await rect(page, card), await rect(page, '#stage')];
    expect(large.top).toBe(stage.top);
    expect(large.bottom).toBeCloseTo(844, 1);
    await page.locator('.card-size:not(.card-fold)').tap();
    expect(await rect(page, card)).toEqual(small);
    await expect(page.locator('.card-fold')).toBeHidden();
    await expect(close(page)).toHaveAccessibleName(/Close/);
    await close(page).tap();
    await expect(page.locator(card)).toBeHidden();
    expect(await position(page)).not.toContain('sel=');
  });

  test('a name of the list shows its part, an arrow only opens its rows, and Escape closes the list', async ({ page }) => {
    await openPhone(page, CAMPFIRE);
    await ready(page);
    const start = await position(page);
    await page.locator('#parts').tap();
    await page.locator('.row[data-key="ruby-folder:app"] .chev').tap();
    await expect(page.locator('#aside')).toBeVisible();
    expect(await position(page)).toBe(start);
    await page.locator(`.row[data-key="ruby-folder:app/models"] .name`).tap();
    await expect(page.locator('#aside')).toBeHidden();
    await expect(page.locator('.card-label')).toHaveText('models');
    await page.locator('#parts').tap();
    await page.keyboard.press('Escape');
    await expect(page.locator('#aside')).toBeHidden();
    await expect(page.locator('#parts')).toBeFocused();
    await expect(page.locator('.card-label')).toHaveText('models');
    // The choice for a computer is not changed.
    expect(await page.evaluate(() => Object.keys(localStorage))).toEqual([]);
  });

  test('the hint goes at the first tap, and Fit shows the complete picture', async ({ page }) => {
    await openPhone(page, CAMPFIRE);
    await ready(page);
    await page.locator('#fit').tap();
    const [map, stage] = [await rect(page, '#map .frame'), await rect(page, '#stage')];
    expect(map.left >= stage.left && map.right <= stage.right).toBe(true);
    const fitted = await viewBox(page);
    await page.locator(`${boxOf(CONTROLLERS)} .shape`).tap();
    await expect(page.locator('#note')).not.toContainText('Tap a box');
    await close(page).tap();
    await expect(page.locator('#note')).not.toContainText('Tap a box');
    expect((await viewBox(page)).split(' ')[2]).toBe(fitted.split(' ')[2]);
  });

  test('the numbers of the change are in one row, and the legend is inside the screen', async ({ page }) => {
    await openPhone(page, CAMPFIRE, { hash: 'view=change' });
    await ready(page);
    const tops = await page.locator('.note .tally').evaluateAll((all) => all.map((node) => node.getBoundingClientRect().top));
    expect(tops.length).toBe(4);
    expect(new Set(tops).size).toBe(1);
    await page.locator('.legend-button').tap();
    const at = await rect(page, '#legend');
    expect(at.left >= 0 && at.right <= 390 && at.bottom <= 844).toBe(true);
    await expect(page.locator('#size')).toBeHidden();
  });

  test('a finger can read all of a long line of facts', async ({ page }) => {
    await openPhone(page, 'docs-rs');
    await ready(page);
    const at = await page.locator('.facts-text').evaluate((node) => {
      node.scrollTop = 10_000;
      const last = document.createRange();
      last.selectNodeContents(node);
      return { more: node.scrollHeight - node.clientHeight, end: last.getBoundingClientRect().bottom - node.getBoundingClientRect().bottom, flow: getComputedStyle(node).overflowY };
    });
    expect(at.more).toBeGreaterThan(0);
    expect(at.end).toBeLessThan(1);
    expect(at.flow).toBe('auto');
  });

  test('a followed address shows its way over the panel', async ({ page }) => {
    await openPhone(page, 'workshop', { data: snapshot(pages().workshop), hash: `follow=${encodeURIComponent('ANY /repairs/{id}/close')}` });
    await ready(page);
    await expect(page.locator(card)).toBeVisible();
    const panel = await rect(page, card);
    expect(panel.left >= 0 && panel.right <= 390 && panel.bottom <= 844).toBe(true);
    const first = await rect(page, '#map .box.on-way .shape');
    expect(first.top).toBeLessThan(panel.top);
  });
});
