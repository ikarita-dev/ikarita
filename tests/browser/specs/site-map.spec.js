// The live map of the home page (14e, "The live map"): the four tabs, the
// switch between the two example apps, with the mouse, the keyboard, a
// screen reader, on a phone and with no script.

const { test, expect } = require('../support/test');
const { service, watch } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const HOME = () => `${service().origin}/`;
const live = (page) => page.frameLocator('.frame iframe');
const box = (page, part) => live(page).locator(`#map .box[data-part="${part}"]`);
const view = (page, name) => expect(live(page).locator(`#views [data-view="${name}"]`)).toHaveAttribute('aria-selected', 'true');
const app = (page, name) => page.getByRole('radiogroup', { name: 'The same app in' }).getByRole('radio', { name });
const framed = (page) => page.evaluate(() => {
  const { pathname, hash } = document.querySelector('.frame iframe').contentWindow.location;
  return pathname + hash;
});
const LIB = 'js-folder:lib';
const SERVICES = 'ruby-folder:app/services';

test('the tabs move the live map, and the page does not jump', async ({ page }) => {
  await page.addInitScript(() => { if (window === window.top && !sessionStorage.seen) { sessionStorage.seen = '1'; localStorage.setItem('kept', '1'); } });
  const problems = await watch(page);
  await page.goto(HOME(), { waitUntil: 'networkidle' });
  await expect(box(page, 'js-folder:app')).toBeVisible();
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  // The map starts with its tree hidden, and the choice of the visitor
  // for the shared maps is not changed. The page has the bar of the map.
  await expect(live(page).locator('#aside')).toBeHidden();
  await expect(live(page).locator('header.bar')).toBeHidden();
  expect(await page.evaluate(() => Object.keys(localStorage))).toEqual(['kept']);

  await page.locator('#tab-3').click();
  await view(page, 'change');
  await expect(page.locator('#panel-3')).toBeVisible();
  await expect(page.locator('#panel-1')).toBeHidden();
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#tab-4')).toBeFocused();
  await view(page, 'impact');
  await page.keyboard.press('ArrowRight');
  await expect(page.locator('#tab-1')).toHaveAttribute('aria-selected', 'true');
  await view(page, 'structure');
  await page.waitForTimeout(300);
  expect(await page.evaluate(() => window.scrollY)).toBe(0);
  expect(problems).toEqual([]);
});

test('each tab shows its view completely in the two apps, and tells one story', async ({ page }) => {
  await page.goto(HOME(), { waitUntil: 'networkidle' });
  // The boxes that are not complete between the top, the line of facts and
  // the sides of the stage; the card can be over a box.
  const cut = () => live(page).locator('#stage').evaluate((stage) => {
    const area = stage.getBoundingClientRect();
    const bottom = document.getElementById('facts').getBoundingClientRect().top;
    return [...document.querySelectorAll('#map .box:not(.path-box)')].filter((item) => {
      const at = item.getBoundingClientRect();
      return at.left < area.left || at.right > area.right || at.top < area.top || at.bottom > bottom;
    }).map((item) => item.dataset.part);
  });
  for (const [name, part] of [['Next.js', LIB], ['Rails', SERVICES]]) {
    await app(page, name).check({ force: true });
    for (const before of [2, 4, 1]) {
      await page.locator(`#tab-${before}`).click();
      await expect(live(page).locator('section.card')).toBeVisible({ visible: before !== 1 });
      if (before !== 1) await expect(box(page, part)).toHaveClass(/selected/);
      await page.locator('#tab-3').click();
      await expect(box(page, 'service:stripe')).toHaveClass(/m-new/);
      await expect.poll(cut, { message: `${name}: tab 3 after tab ${before}` }).toEqual([]);
      await page.locator('#tab-1').click();
      await view(page, 'structure');
      await expect.poll(cut, { message: `${name}: tab 1 after tab 3` }).toEqual([]);
    }
    // The words can be read with no zoom.
    expect(Number.parseInt(await live(page).locator('#percent').innerText(), 10), name).toBeGreaterThanOrEqual(75);
  }
});

test('the switch shows the same tab in the other app, and Back leaves the page', async ({ page }) => {
  await page.goto('about:blank');
  await page.goto(HOME(), { waitUntil: 'networkidle' });
  await expect(app(page, 'Next.js')).toBeChecked();
  await page.locator('#tab-4').click();
  // The link to the code is last in the line, so nothing moves when it goes.
  const code = page.locator('.caption').getByRole('link', { name: 'See its code on GitHub' });
  await expect(code).toHaveAttribute('href', 'https://github.com/ikarita-dev/bike-workshop');
  const place = () => page.locator('.known').evaluate((own) => own.getBoundingClientRect().top + scrollY);
  const before = await place();
  await page.locator('.same-app label', { hasText: 'Rails' }).click();
  await expect(code).toBeHidden();
  expect(await place()).toBe(before);
  await view(page, 'impact');
  await expect(box(page, SERVICES)).toHaveClass(/selected/);
  expect(await framed(page)).toBe(`/example/rails#view=impact&sel=${SERVICES}`);
  await expect(page.locator('.caption')).toContainText('The live map of a bike workshop, an example app in Rails. Open it full size');
  await expect(page.locator('.caption a').first()).toHaveAttribute('href', '/example/rails');
  await expect(page.locator('.frame iframe')).toHaveAttribute('title', 'The live map of a bike workshop in Rails');
  await expect(page.locator('#tab-4')).toHaveAttribute('aria-selected', 'true');
  await page.goBack();
  expect(page.url()).toBe('about:blank');
});

test('the switch works with the keyboard and has its names', async ({ page, browserName }) => {
  await page.goto(HOME(), { waitUntil: 'networkidle' });
  await page.locator('#tab-1').focus();
  // Tab goes from the tabs to the switch. Safari goes to a choice only with
  // Option and Tab, as its setting says.
  await page.keyboard.press(browserName === 'webkit' ? 'Alt+Tab' : 'Tab');
  await expect(app(page, 'Next.js')).toBeFocused();
  // A person sees where the keyboard is.
  const ring = (name) => page.locator('.same-app label', { hasText: name }).locator('span').evaluate((span) => getComputedStyle(span).outlineStyle);
  await page.keyboard.press('ArrowRight');
  await expect(app(page, 'Rails')).toBeFocused();
  await expect(app(page, 'Rails')).toBeChecked();
  expect(await ring('Rails')).toBe('solid');
  expect(await ring('Next.js')).toBe('none');
  await expect(box(page, 'ruby-folder:app/controllers')).toBeVisible();
  await page.keyboard.press('ArrowLeft');
  await expect(app(page, 'Next.js')).toBeChecked();
  await expect(box(page, 'js-folder:app')).toBeVisible();
  // The arrow keys of the switch leave the tab as it is.
  await expect(page.locator('#tab-1')).toHaveAttribute('aria-selected', 'true');
});

// The page of the map is never narrower than 1024 px (12b): a frame with less
// cuts its card and its buttons.
test('the choice of the app covers nothing of the map, and the map is never cut', async ({ page }) => {
  for (const width of [1080, 1179, 1180, 1280, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    await page.goto(HOME(), { waitUntil: 'networkidle' });
    const [frame, choice, map] = await Promise.all(['.frame', '.same-app', '.frame iframe'].map((one) => page.locator(one).boundingBox()));
    expect(map.width, `${width}`).toBeGreaterThanOrEqual(1024);
    expect(map.x + map.width, `${width}`).toBeLessThanOrEqual(frame.x + frame.width);
    expect(choice.x + choice.width <= map.x || choice.y + choice.height <= map.y, `${width}`).toBe(true);
    // One above the other in the column, side by side in the row.
    const [next, rails] = await Promise.all([0, 1].map((at) => page.locator('.same-app label').nth(at).boundingBox()));
    expect(rails.y > next.y, `${width}`).toBe(width >= 1180);
    expect(await live(page).locator('#fit').evaluate((fit) => fit.getBoundingClientRect().right <= window.innerWidth), `${width}`).toBe(true);
  }
  // Narrower: a picture in place of the live map.
  await page.setViewportSize({ width: 1079, height: 900 });
  await expect(page.locator('.frame iframe')).toBeHidden();
  await expect(page.locator('.map .small:visible img')).toHaveCount(1);
});

test('no other site can frame a shared map, and the home page frames only the live map', async ({ page }) => {
  const { origin, shares } = service();
  const shared = await page.request.get(`${origin}/s/${shares.fleet.id}`);
  expect(shared.headers()['content-security-policy']).toContain("frame-ancestors 'none'");
  await page.goto(HOME(), { waitUntil: 'networkidle' });
  await expect(page.locator('iframe')).toHaveCount(1);
  expect(await framed(page)).toMatch(/^\/example(#|$)/);
});

test('the complete page of an example keeps its bar', async ({ page }) => {
  for (const path of ['example', 'example/rails']) {
    await page.goto(`${HOME()}${path}`);
    await expect(page.locator('header.bar')).toBeVisible();
    await expect(page.locator('#map .path-box')).toBeVisible();
  }
});

test.describe('on a phone', () => {
  test.use({ viewport: { width: 390, height: 844 } });

  test('a picture shows for each tab of each app, and no live map loads', async ({ page }) => {
    const asked = [];
    page.on('request', (request) => asked.push(new URL(request.url()).pathname));
    await page.goto(HOME(), { waitUntil: 'networkidle' });
    const shown = page.locator('.map .small:visible img');
    for (const [name, key] of [['Next.js', 'next'], ['Rails', 'rails']]) {
      await page.locator('.same-app label', { hasText: name }).click();
      for (const [at, picture] of ['structure', 'card', 'change', 'impact'].entries()) {
        await page.locator(`#tab-${at + 1}`).click();
        await expect(shown).toHaveCount(1);
        await expect(shown).toHaveAttribute('src', `/site/img/${key}-${picture}.webp`);
        await expect(shown).toHaveAttribute('alt', new RegExp(`^The bike workshop in ${name}: `));
        // The picture has the size that the page says.
        await expect.poll(() => shown.evaluate((img) => Math.abs(img.naturalWidth / img.naturalHeight - Number(img.getAttribute('width')) / Number(img.getAttribute('height'))))).toBeLessThan(0.01);
      }
      await page.locator('#tab-1').click();
      // The sentence says that a request comes in at the left: it is there.
      expect(await page.locator('.map .small:visible').evaluate((shot) => shot.scrollLeft), name).toBe(0);
    }
    expect(asked.filter((path) => path.startsWith('/example') || path.startsWith('/v/'))).toEqual([]);
    // Each choice is large enough for a finger.
    for (const label of await page.locator('.same-app label').all()) expect((await label.boundingBox()).height).toBeGreaterThanOrEqual(44);
  });
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });

  test('the first picture shows, and no switch and no empty frame', async ({ page }) => {
    for (const width of [390, 1440]) {
      await page.setViewportSize({ width, height: 900 });
      await page.goto(HOME());
      await expect(page.locator('.map .small:visible img')).toHaveAttribute('src', '/site/img/next-structure.webp');
      await expect(page.locator('.same-app')).toBeHidden();
      await expect(page.locator('.frame iframe')).toBeHidden();
    }
  });
});
