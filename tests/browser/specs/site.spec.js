// The tests of the site (14e, "Tests", 6) against the local share service
// in Chromium, Firefox and WebKit: each route with its headers, no error
// and no other origin, the links, the live map with its tabs, Copy, the
// menu of the guide, the width on a phone, the contrast, and the pages
// without JavaScript.

const { test, expect } = require('@playwright/test');
const { service, PAGES, GUIDE, watch, lowContrast } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;
const WIDTHS = [360, 390, 768, 1024, 1440];

const SITE = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";
const POLICIES = {
  '/': SITE.replace("font-src 'self';", "font-src 'self'; frame-src 'self';"),
  '/example': SITE.replace(" font-src 'self';", '').replace("frame-ancestors 'none'", "frame-ancestors 'self'"),
};

for (const path of [...PAGES, '/example']) {
  test(`${path} has its headers, no error and no other origin`, async ({ page }) => {
    const problems = await watch(page);
    const answer = await page.goto(at(path), { waitUntil: 'networkidle' });
    expect(answer.status()).toBe(200);
    const headers = answer.headers();
    expect(headers['content-security-policy']).toBe(POLICIES[path] || SITE);
    expect(headers['cache-control']).toBe('public, max-age=3600');
    expect(headers['referrer-policy']).toBe('no-referrer');
    expect(headers['set-cookie']).toBeUndefined();
    if (path !== '/example') {
      await expect(page.locator('h1')).toHaveCount(1);
      // The two fonts of the site are loaded from this origin.
      const fonts = await page.evaluate(async () => {
        await document.fonts.ready;
        return [...document.fonts].filter((font) => font.status === 'loaded').map((font) => font.family.replaceAll('"', '')).sort();
      });
      expect(fonts).toEqual(['DM Sans', 'Inconsolata']);
    }
    expect(problems).toEqual([]);
  });
}

test('an address that is not a page says so, with the ways on, and /guide goes to /guide/', async ({ page }) => {
  for (const path of ['/guide/none', '/privacy/', '/docs', '/guide/start']) {
    const answer = await page.goto(at(path));
    expect(answer.status(), path).toBe(404);
    await expect(page.locator('main h1')).toHaveText('This page does not exist');
    expect(await page.locator('main a').evaluateAll((all) => all.map((a) => a.getAttribute('href')))).toEqual(['/', '/guide/']);
    await expect(page.locator('main')).not.toContainText('map cannot be opened');
  }
  // An address of a shared map keeps the words of the shared map.
  for (const path of ['/s/AAAAAAAAAAAAAAAAAAAAAA', '/s/short', '/s/']) {
    const answer = await page.goto(at(path));
    expect(answer.status(), path).toBe(404);
    await expect(page.locator('main h1')).toHaveText('The map cannot be opened');
    await expect(page.locator('main .message')).toContainText('This shared map does not exist.');
  }
  await page.goto(at('/guide'));
  expect(new URL(page.url()).pathname).toBe('/guide/');
});

test('each link inside the site opens, and its fragment exists', async ({ page, request }) => {
  const links = new Set();
  for (const path of PAGES) {
    await page.goto(at(path));
    for (const href of await page.locator('a[href]').evaluateAll((all) => all.map((a) => a.href))) {
      if (href.startsWith(`${service().origin}/`)) links.add(href);
    }
  }
  expect(links.size).toBeGreaterThan(PAGES.length);
  for (const link of links) {
    const { hash } = new URL(link);
    const answer = await request.get(link);
    expect(answer.status(), link).toBe(200);
    if (hash) expect(await answer.text(), link).toContain(`id="${hash.slice(1)}"`);
  }
});

test('the tabs move the live map, and the page does not jump', async ({ page }) => {
  await page.addInitScript(() => { if (window === window.top && !sessionStorage.seen) { sessionStorage.seen = '1'; localStorage.setItem('kept', '1'); } });
  const problems = await watch(page);
  await page.goto(at('/'), { waitUntil: 'networkidle' });
  const map = page.frameLocator('.frame iframe');
  await expect(map.locator('#map .box').first()).toBeVisible();
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  // The map starts with its tree hidden, and the choice of the visitor
  // for the shared maps is not changed.
  await expect(map.locator('#aside')).toBeHidden();
  expect(await page.evaluate(() => Object.keys(localStorage))).toEqual(['kept']);

  await page.locator('#tab-3').click();
  await expect(map.locator('#views [data-view="change"]')).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('#panel-3')).toBeVisible();
  await expect(page.locator('#panel-1')).toBeHidden();
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#tab-4')).toBeFocused();
  await expect(map.locator('#views [data-view="impact"]')).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#tab-1')).toHaveAttribute('aria-selected', 'true');
  await expect(map.locator('#views [data-view="structure"]')).toHaveAttribute('aria-selected', 'true');
  expect(problems).toEqual([]);
});

test('each tab shows its view completely, whatever tab was before it', async ({ page }) => {
  await page.goto(at('/'), { waitUntil: 'networkidle' });
  const map = page.frameLocator('.frame iframe');
  await expect(map.locator('#map .box')).toHaveCount(9);
  // The boxes of the live map that are not complete between the note, the
  // line of facts and the sides of the stage.
  const cut = () => map.locator('#stage').evaluate((stage) => {
    const area = stage.getBoundingClientRect();
    const bottom = document.getElementById('facts').getBoundingClientRect().top;
    return [...document.querySelectorAll('#map .box')].filter((box) => {
      const at = box.getBoundingClientRect();
      return at.left < area.left || at.right > area.right || at.top < area.top || at.bottom > bottom;
    }).map((box) => box.dataset.part);
  });
  for (const before of [2, 4, 1]) {
    await page.locator(`#tab-${before}`).click();
    await page.waitForTimeout(300);
    await page.locator('#tab-3').click();
    // The removed part shows only in the change view.
    await expect(map.locator('#map .box')).toHaveCount(10);
    await expect(map.locator('#map .box[data-part="crate:shop-legacy-export"]')).toBeVisible();
    await expect.poll(cut, { message: `tab 3 after tab ${before}` }).toEqual([]);
    await page.locator('#tab-1').click();
    await expect(map.locator('#map .box')).toHaveCount(9);
    await expect.poll(cut, { message: 'tab 1 after tab 3' }).toEqual([]);
  }
});

test('no other site can frame a shared map, and the home page frames only the live map', async ({ page }) => {
  const { origin, shares } = service();
  const shared = await page.request.get(`${origin}/s/${shares.fleet.id}`);
  expect(shared.headers()['content-security-policy']).toContain("frame-ancestors 'none'");
  await page.goto(at('/'));
  expect(await page.locator('iframe').evaluateAll((all) => all.map((frame) => new URL(frame.src).pathname))).toEqual(['/example']);
});

test('Copy copies the command, and a Copy button shows only with the script', async ({ page, browserName }) => {
  await page.addInitScript(() => {
    Object.defineProperty(navigator, 'clipboard', { value: { writeText: (text) => { window.copied = text; return Promise.resolve(); } } });
  });
  for (const path of ['/', ...GUIDE]) {
    await page.goto(at(path));
    for (const button of await page.locator('.copy').all()) {
      const text = await button.getAttribute('data-copy');
      const shown = await button.locator('xpath=preceding-sibling::code').innerText();
      expect(shown.replace(/\s+/g, ' ').trim(), `${browserName} ${path}`).toBe(text);
      await button.click();
      await expect(button).toHaveText('Copied');
      expect(await page.evaluate(() => window.copied)).toBe(text);
    }
  }
});

// The ways to install, in their order (D530): the install script, then
// cargo binstall, then cargo install, which names its needs.
test('the install commands come in their order and name the version of the site', async ({ page }) => {
  await page.goto(at('/'));
  const home = await page.locator('#install .options .copy').evaluateAll((all) => all.map((b) => b.dataset.copy));
  expect(home[0]).toMatch(/^curl -fsSL https:\/\/[a-z]+\.dev\/install\.sh \| sh$/);
  expect(home[1]).toMatch(/^cargo binstall [a-z]+@\d+\.\d+\.\d+/);
  await page.goto(at('/guide/'));
  const start = await page.locator('section[aria-labelledby="install"] .copy').evaluateAll((all) => all.map((b) => b.dataset.copy));
  expect(start).toHaveLength(3);
  expect(start[0]).toBe(home[0]);
  expect(start[1]).toBe(home[1]);
  expect(start[2]).toMatch(/^cargo install [a-z]+ --locked --version \d+\.\d+\.\d+/);
  await expect(page.locator('section[aria-labelledby="install"]')).toContainText('needs Rust 1.89 or later and a C compiler');
  await expect(page.locator('section[aria-labelledby="install"] a[href="/guide/use-it-with-your-agent#prompt"]')).toHaveCount(1);
});

// The install script and the page for agents are text at the top of the
// site (D539); the script installs the version of the site (D531).
test('/install.sh and /llms.txt are text, with the version of the site', async ({ request }) => {
  const version = /data-copy="cargo install [a-z]+ --locked --version ([^"]+)"/.exec(await (await request.get(at('/guide/'))).text())[1];
  for (const path of ['/install.sh', '/llms.txt']) {
    const answer = await request.get(at(path));
    expect(answer.status(), path).toBe(200);
    expect(answer.headers()['content-type'], path).toBe('text/plain; charset=utf-8');
    expect(answer.headers()['x-content-type-options'], path).toBe('nosniff');
    const text = await answer.text();
    expect(text, path).not.toContain('{{');
    expect(text, path).toContain(version);
  }
  const script = await (await request.get(at('/install.sh'))).text();
  expect(script.startsWith('#!/bin/sh\n')).toBe(true);
  expect(script).toContain(`SITE_VERSION="${version}"`);
  const llms = await (await request.get(at('/llms.txt'))).text();
  expect(llms).toContain('/install.sh | sh');
  expect(llms).toContain('share --days 7 --json');
});

// The prompt for an agent (D538): the same text on the home page and in
// the guide, which names the page for agents and forbids `map`.
test('the prompt for an agent is the same on the home page and in the guide', async ({ page }) => {
  const prompts = [];
  for (const path of ['/', '/guide/use-it-with-your-agent']) {
    await page.goto(at(path));
    await expect(page.locator('.agent-ask'), path).toHaveCount(1);
    prompts.push(await page.locator('.agent-ask .copy').getAttribute('data-copy'));
  }
  expect(prompts[0]).toBe(prompts[1]);
  expect(prompts[0]).toMatch(/^Read https:\/\/[a-z]+\.dev\/llms\.txt\. /);
  expect(prompts[0]).toMatch(/Do not run `[a-z]+ map` and do not change the repositories\.$/);
  await expect(page.locator('#prompt')).toBeVisible();
});

test('the hero says the platforms under its main sentence', async ({ page }) => {
  await page.goto(at('/'));
  await expect(page.locator('.hero .lede + p')).toHaveText('For macOS and Linux. Windows is not supported yet.');
});

// The words of the hero were chosen by the owner (D240): the title, then
// the subtitle, then the lede. The buttons and the commands stay in the
// first screen of a desktop.
test('the hero has its title, its subtitle and its lede, and fits the first screen', async ({ page }) => {
  await page.goto(at('/'));
  await expect(page.locator('h1')).toHaveText('Understand any codebase at a glance.');
  const subtitle = page.locator('.hero h1 + .subtitle');
  await expect(subtitle).toHaveText('The map of your code');
  expect(await subtitle.evaluate((node) => node.tagName)).toBe('P');
  await expect(page.locator('.hero .subtitle + .lede')).toContainText('reads Rust, Go, TypeScript, JavaScript and Ruby code');
  await expect(page.locator('meta[property="og:image:alt"]')).toHaveAttribute('content', /Understand any codebase at a glance\.$/);
  for (const selector of ['.hero .actions', '.hero .term']) {
    const box = await page.locator(selector).boundingBox();
    expect(box.y + box.height, selector).toBeLessThanOrEqual(900);
  }
});

// The need depends on the language of the code (D247).
test('Install and Start say what each language needs', async ({ page }) => {
  for (const [path, needs] of [['/', '.needs'], ['/guide/', '#install ~ p']]) {
    await page.goto(at(path));
    const text = page.locator(needs).first();
    await expect(text).toContainText('git 2.31 or later');
    await expect(text).toContainText('TypeScript, JavaScript and Ruby need nothing more');
  }
});

test('Install shows each platform with its status, and its detail on focus and on hover', async ({ page }) => {
  const platforms = [
    ['macOS', 'Supported', 'macOS: arm64 and x86-64'],
    ['Linux', 'Supported', 'Linux: arm64 and x86-64, a static binary'],
    ['Windows', 'Not yet', 'Windows is not supported yet'],
  ];
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 900 });
    for (const path of ['/', '/guide/']) {
      await page.goto(at(path));
      const list = page.getByRole('list', { name: 'Platforms' });
      await expect(list.getByRole('listitem')).toHaveCount(platforms.length);
      for (const [name, status, detail] of platforms) {
        const platform = list.getByRole('group', { name: `${name}: ${status}`, exact: true });
        await expect(platform).toHaveAccessibleDescription(detail);
        // The status is a text, not only a colour.
        await expect(platform.getByText(status, { exact: true })).toBeVisible();
        const tip = platform.locator('.platform-tip');
        await expect(tip).toBeHidden();
        for (const show of ['focus', 'hover']) {
          await platform[show]();
          await expect(tip, `${path} ${name} ${show} at ${width}`).toBeVisible();
          await expect(tip).toHaveText(detail);
          const box = await tip.boundingBox();
          expect(box.x, `${path} ${name} at ${width}`).toBeGreaterThanOrEqual(0);
          expect(box.x + box.width, `${path} ${name} at ${width}`).toBeLessThanOrEqual(width);
          if (show === 'focus') await platform.blur(); else await page.mouse.move(0, 0);
          await expect(tip).toBeHidden();
        }
      }
    }
  }
});

test('the keyboard reaches each platform', async ({ page, browserName }) => {
  await page.goto(at('/'));
  const platforms = page.getByRole('list', { name: 'Platforms' }).getByRole('group');
  await platforms.first().focus();
  for (const place of [1, 2]) {
    await page.keyboard.press('Tab');
    await expect(platforms.nth(place), browserName).toBeFocused();
    await expect(platforms.nth(place).locator('.platform-tip')).toBeVisible();
  }
});

for (const width of WIDTHS) {
  test(`no page scrolls sideways at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    for (const path of [...PAGES, '/nothing', '/s/short']) {
      await page.goto(at(path));
      const wide = await page.evaluate(() => Math.max(document.documentElement.scrollWidth, document.body.scrollWidth));
      expect(wide, path).toBeLessThanOrEqual(width);
      // Nothing is cut off either: the body clips what is too wide.
      const cut = await page.evaluate((limit) => [...document.querySelectorAll('main *, header *, footer *')]
        .filter((e) => e.checkVisibility() && !e.closest('.pan, .g-help, .skip, .sr-only, .browser-top') && e.getBoundingClientRect().right > limit + 0.5)
        .map((e) => `${e.tagName} ${e.className}`), width);
      expect(cut, path).toEqual([]);
    }
  });
}

test('a close picture of the guide shows at its own size, so its text can be read', async ({ page }) => {
  for (const width of WIDTHS) {
    await page.setViewportSize({ width, height: 900 });
    let count = 0;
    for (const path of GUIDE) {
      await page.goto(at(path));
      for (const image of await page.locator('.close img').all()) {
        const size = await image.evaluate((img) => img.getBoundingClientRect().width / Number(img.getAttribute('width')));
        expect(size, `${path} at ${width}`).toBeGreaterThan(0.95);
        count += 1;
      }
    }
    // The change view and the start, at each width. The picture of a
    // shared link shows the whole page with its card, so it has the width
    // of the column.
    expect(count).toBe(2);
  }
});

test('each text has the contrast of AA', async ({ page }) => {
  for (const width of [390, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    for (const path of [...PAGES, '/nothing', '/s/short']) {
      await page.goto(at(path));
      const { count, low } = await page.evaluate(lowContrast);
      expect(count).toBeGreaterThan(15);
      expect(low, `${path} at ${width}`).toEqual([]);
    }
  }
});

test('the menu of the guide marks its page and works with the keyboard', async ({ page }) => {
  for (const path of GUIDE) {
    await page.goto(at(path));
    const menu = page.locator('nav.g-menu a');
    await expect(menu).toHaveCount(GUIDE.length);
    await expect(page.locator('nav.g-menu a[aria-current="page"]')).toHaveAttribute('href', path);
  }
  await page.goto(at('/guide/'));
  await page.locator('nav.g-menu a').nth(1).focus();
  await page.keyboard.press('Enter');
  await page.waitForURL(at('/guide/read-the-map'));
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false, viewport: { width: 390, height: 800 } });

  test('the pages show their text, and the menu of the guide opens with the keyboard', async ({ page }) => {
    await page.goto(at('/'));
    await expect(page.locator('#panel-1 img')).toBeVisible();
    await expect(page.locator('.copy').first()).toBeHidden();
    await expect(page.locator('#install .command code').first()).toContainText('/install.sh | sh');
    await page.goto(at('/guide/'));
    const menu = page.locator('.g-menu-small');
    await expect(menu.locator('a').first()).toBeHidden();
    await menu.locator('summary').focus();
    await page.keyboard.press('Enter');
    await expect(menu.locator('a').first()).toBeVisible();
    await menu.locator('a').nth(6).click();
    await page.waitForURL(at('/guide/commands'));
  });
});
