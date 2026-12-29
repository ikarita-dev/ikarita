// The Docs of the site (39a): the menu of its groups in each width, and the
// wide bar with its two doors. The narrow one is in site-menu.spec.js.

const { test, expect } = require('../support/test');
const { service, DOCS } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;

test('the menu of the Docs shows its page, also when the window is lower than the menu', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 700 });
  for (const path of DOCS.slice(1)) {
    await page.goto(at(path));
    const here = page.locator('nav.g-menu a[aria-current="page"]');
    await expect(here).toHaveAttribute('href', path);
    await expect(here, path).toBeInViewport({ ratio: 1 });
    // The page itself stays at its start.
    expect(await page.evaluate(() => window.scrollY), path).toBe(0);
  }
});

// The fade covers the last page only while more of the menu is below.
test('the lower edge of the menu fades while more is below, and covers no page at the end', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  await page.goto(at('/docs/ruby'));
  const menu = page.locator('nav.g-menu');
  const room = () => menu.evaluate((nav) => nav.getBoundingClientRect().bottom - nav.querySelector('ul:last-of-type li:last-child').getBoundingClientRect().bottom);
  expect(await menu.evaluate((nav) => nav.scrollHeight > nav.clientHeight)).toBe(true);
  expect(await menu.evaluate((nav) => getComputedStyle(nav, '::after').backgroundImage)).toContain('linear-gradient');
  expect(await room()).toBeLessThan(0);
  await menu.evaluate((nav) => { nav.scrollTop = nav.scrollHeight; });
  expect(await room()).toBeGreaterThanOrEqual(55);
});

test('the closed menu of a phone says where the reader is, and opens each group', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto(at('/docs/problems'));
  const menu = page.locator('.g-menu-small');
  await expect(menu.locator('summary')).toHaveText('Docs Problems and repairs');
  await expect(menu.locator('.g-menu-title').first()).toBeHidden();
  await menu.locator('summary').click();
  await expect(menu.locator('.g-menu-title')).toHaveText(['Set up', 'The map', 'Your stack', 'Commands and settings', 'Sharing and privacy', 'When something is wrong']);
  await menu.getByRole('link', { name: 'Ruby and Rails' }).click();
  await page.waitForURL(at('/docs/ruby'));
});

test('the wide bar has the two doors side by side', async ({ page }) => {
  for (const width of [861, 1024, 1440]) {
    await page.setViewportSize({ width, height: 800 });
    for (const path of ['/', '/guide/', '/docs/']) {
      await page.goto(at(path));
      const doors = page.locator('.nav > a[href="/guide/"], .nav > a[href="/docs/"]');
      await expect(doors).toHaveText(['Guide', 'Docs']);
      const [guide, docs] = await doors.evaluateAll((all) => all.map((door) => door.getBoundingClientRect().toJSON()));
      expect(docs.y, `${path} at ${width}`).toBe(guide.y);
      expect(docs.x - guide.right, `${path} at ${width}`).toBeGreaterThan(12);
      const marked = await page.locator('.nav > [aria-current="page"]').evaluateAll((all) => all.map((door) => door.getAttribute('href')));
      expect(marked).toEqual(path === '/' ? [] : [path]);
    }
  }
});

// The menu is longer than a window: each edge fades only while more is there.
test('the upper edge of the menu fades only when a part of the menu is above', async ({ page }) => {
  await page.setViewportSize({ width: 1440, height: 900 });
  const shade = () => page.locator('.g-menu-docs').evaluate((menu) => getComputedStyle(menu, '::before').opacity);
  await page.goto(at('/docs/install'));
  expect(await shade()).toBe('0');
  await page.goto(at('/docs/limits'));
  await expect.poll(shade).toBe('1');
  await page.locator('.g-menu-docs').evaluate((menu) => { menu.scrollTop = 0; });
  await expect.poll(shade).toBe('0');
});
