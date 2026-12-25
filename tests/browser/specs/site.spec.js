// The tests of the site (14e, "Tests", 6) against the local share service
// in Chromium, Firefox and WebKit: each route with its headers, no error
// and no other origin, the links, Copy, the menu of the guide, the width on a phone, the contrast, and the pages
// without JavaScript.

const { test, expect } = require('@playwright/test');
const { service, PAGES, GUIDE, watch, lowContrast } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;
const WIDTHS = [360, 390, 768, 1024, 1440];

const SITE = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; font-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";
const EXAMPLE = SITE.replace(" font-src 'self';", '').replace("frame-ancestors 'none'", "frame-ancestors 'self'");
const POLICIES = {
  '/': SITE.replace("font-src 'self';", "font-src 'self'; frame-src 'self';"),
  '/example': EXAMPLE,
  '/example/rails': EXAMPLE,
};

for (const path of [...PAGES, '/example', '/example/rails']) {
  test(`${path} has its headers, no error and no other origin`, async ({ page }) => {
    const problems = await watch(page);
    const answer = await page.goto(at(path), { waitUntil: 'networkidle' });
    expect(answer.status()).toBe(200);
    const headers = answer.headers();
    expect(headers['content-security-policy']).toBe(POLICIES[path] || SITE);
    expect(headers['cache-control']).toBe('public, max-age=3600');
    expect(headers['referrer-policy']).toBe('no-referrer');
    expect(headers['set-cookie']).toBeUndefined();
    if (!path.startsWith('/example')) {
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

test('the hero says the languages under its main sentence, and the platforms', async ({ page }) => {
  await page.goto(at('/'));
  // The words of the owner: the tool needs no LLM (30b).
  await expect(page.locator('.hero .lede + .no-llm')).toHaveText('ikarita itself uses no LLM. It reads your code and draws the map.');
  const languages = page.locator('.hero .languages');
  for (const name of ['Rust', 'Go', 'TypeScript', 'JavaScript', 'Ruby', 'PHP', 'Python']) await expect(languages).toContainText(name);
  await expect(page.locator('.hero-agent .lede-note')).toHaveText('For macOS and Linux. Windows is not supported yet.');
});

// The words of the hero were chosen by the owner (D240): the title, then
// the subtitle. The buttons and the start of the map stay in the first
// screen of a desktop.
test('the hero has its title, its subtitle and its lede, and fits the first screen', async ({ page }) => {
  await page.goto(at('/'));
  await expect(page.locator('h1')).toHaveText('Understand any codebase at a glance.');
  const subtitle = page.locator('.hero h1 + .subtitle');
  await expect(subtitle).toHaveText('The map of your code');
  expect(await subtitle.evaluate((node) => node.tagName)).toBe('P');
  await expect(page.locator('.hero .subtitle + .lede')).toBeVisible();
  await expect(page.locator('meta[property="og:image:alt"]')).toHaveAttribute('content', /Understand any codebase at a glance\.$/);
  const bottom = async (selector) => { const box = await page.locator(selector).boundingBox(); return box.y + box.height; };
  for (const selector of ['.hero .actions', '.hero .languages', '.map-top']) expect(await bottom(selector), selector).toBeLessThanOrEqual(900);
  expect((await page.locator('.frame').boundingBox()).y).toBeLessThanOrEqual(590);
});

// The need depends on the language of the code (D247).
test('Install and Start say what each language needs', async ({ page }) => {
  for (const [path, needs] of [['/', '.needs'], ['/guide/', '#install ~ p']]) {
    await page.goto(at(path));
    const text = page.locator(needs).first();
    await expect(text).toContainText('git 2.31 or later');
    await expect(text).toContainText('TypeScript, JavaScript, Ruby, PHP and Python need nothing more');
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
    await expect(page.locator('.copy').first()).toBeHidden();
    await expect(page.locator('#by-hand .command code').first()).toContainText('/install.sh | sh');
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
