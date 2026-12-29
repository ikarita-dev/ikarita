// The menu of the site in a narrow window (39a): each link of the wide bar,
// also with no script.

const { test, expect } = require('../support/test');
const { service, PAGES } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;
const LINKS = ['The map', 'Share', 'Guide', 'Docs', 'Examples', 'GitHub'];
const list = (page) => page.locator('.menu ul');
const summary = (page) => page.locator('.menu summary');
const sideways = (page) => page.evaluate(() => document.documentElement.scrollWidth - window.innerWidth);

// How far Install goes over the right side of the text of the page.
const over = (page) => page.evaluate(() => {
  const row = document.querySelector('.bar .in');
  const side = row.getBoundingClientRect().right - Number.parseFloat(getComputedStyle(row).paddingRight);
  return Math.round(document.querySelector('.bar .btn').getBoundingClientRect().right - side);
});

for (const width of [320, 390, 768]) {
  test(`at ${width} px the bar has only the name, the menu and Install, on each page`, async ({ page }) => {
    await page.setViewportSize({ width, height: 844 });
    for (const path of PAGES) {
      await page.goto(at(path));
      await expect(page.locator('.bar .nav > a:visible'), path).toHaveText(['Install']);
      await expect(list(page), path).toBeHidden();
      expect(await sideways(page), path).toBeLessThanOrEqual(0);
      expect(await over(page), path).toBeLessThanOrEqual(0);
      await summary(page).click();
      await expect(list(page).getByRole('link'), path).toHaveText(LINKS);
      expect(await sideways(page), `${path}, open`).toBeLessThanOrEqual(0);
      const tall = [summary(page), page.locator('.bar .btn'), ...await list(page).getByRole('link').all()];
      for (const own of tall) expect((await own.boundingBox()).height, path).toBeGreaterThanOrEqual(44);
      const box = await list(page).boundingBox();
      expect(box.x >= 0 && box.x + box.width <= width, path).toBe(true);
    }
  });

  test(`at ${width} px the menu opens over the page, and nothing moves`, async ({ page }) => {
    await page.setViewportSize({ width, height: 844 });
    await page.goto(at('/docs/ruby'));
    const place = () => page.locator('h1').boundingBox();
    const before = await place();
    await summary(page).click();
    await expect(list(page)).toBeVisible();
    expect(await place()).toEqual(before);
    // No part of the page is over a link.
    for (const link of await list(page).getByRole('link').all()) await link.click({ trial: true });
  });
}

test.describe('in a narrow window', () => {
  test.use({ viewport: { width: 390, height: 844 } });

  test('Escape, a click outside and a link close the menu', async ({ page }) => {
    await page.goto(at('/'));
    await summary(page).focus();
    await page.keyboard.press('Enter');
    await expect(list(page)).toBeVisible();
    await list(page).getByRole('link', { name: 'Docs' }).focus();
    await page.keyboard.press('Escape');
    await expect(list(page)).toBeHidden();
    await expect(summary(page)).toBeFocused();
    await summary(page).click();
    await page.mouse.click(20, 800);
    await expect(list(page)).toBeHidden();
    await summary(page).click();
    await summary(page).click();
    await expect(list(page)).toBeHidden();
    // A place of the same page.
    await summary(page).click();
    await list(page).getByRole('link', { name: 'Share' }).click();
    await expect(page).toHaveURL(at('/#share'));
    await expect(list(page)).toBeHidden();
  });

  test('the menu marks the page of the reader', async ({ page }) => {
    for (const [path, name] of [['/', null], ['/guide/', 'Guide'], ['/docs/ruby', 'Docs'], ['/examples', 'Examples']]) {
      await page.goto(at(path));
      await summary(page).click();
      await expect(list(page).locator('[aria-current="page"]'), path).toHaveText(name ? [name] : []);
    }
  });
});

test('the menu works with no script', async ({ browser }) => {
  const context = await browser.newContext({ viewport: { width: 390, height: 844 }, javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto(at('/'));
  await summary(page).click();
  await list(page).getByRole('link', { name: 'Docs' }).click();
  await expect(page).toHaveURL(at('/docs/'));
  await context.close();
});
