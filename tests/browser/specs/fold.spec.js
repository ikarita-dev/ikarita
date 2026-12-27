// The folded card (12e, D1076) and the button that follows an address from
// the card of its page (D1077): what is behind the card shows, and nothing of
// the selection, the lines, the address or the place of the map is lost.

const { test, expect } = require('../support/test');
const { pages, watch, open, encode, snapshot } = require('../support/page');

test.use({ viewport: { width: 1440, height: 900 } });

const card = (page) => page.locator('.card');
const button = (page, name) => card(page).getByRole('button', { name, exact: true });
const fold = (page) => button(page, 'Fold the card');
const show = (page) => button(page, 'Show the card');
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const top = (page) => card(page).locator('.card-body').evaluate((body) => body.scrollTop);
// The scale and the place of the map.
const camera = (page) => page.evaluate(() => [document.querySelector('#map').getAttribute('viewBox'), document.querySelector('#percent').textContent, JSON.stringify(document.querySelector('#map .frame').getBoundingClientRect())]);
const state = (page) => page.evaluate(() => ({
  hash: window.location.hash,
  tree: document.querySelector('#aside').innerHTML,
  lines: [...document.querySelectorAll('#map .line')].map((line) => `${line.getAttribute('class')} ${getComputedStyle(line).display}`),
  boxes: [...document.querySelectorAll('#map .box')].map((node) => node.outerHTML),
}));
// The texts of the card that a person sees.
const seen = (page) => card(page).locator('.card-content').evaluate((node) => node.innerText.split('\n').map((line) => line.trim()).filter(Boolean));

test('the folded card is one line at the same corner, and nothing else changes', async ({ page }) => {
  const watched = await watch(page, pages().cycles);
  await open(page, pages().cycles, 'sel=js-folder:app');
  const before = [await camera(page), await state(page)];
  const [whole, larger, smaller] = [await card(page).boundingBox(), await button(page, 'Make the card larger').boundingBox(), await fold(page).boundingBox()];
  expect([smaller.width, smaller.height, smaller.y]).toEqual([larger.width, larger.height, larger.y]);
  expect(larger.x - (smaller.x + smaller.width)).toBe(6);
  await expect(fold(page)).toHaveAttribute('title', 'Fold the card');
  await expect(fold(page)).toHaveAttribute('aria-expanded', 'true');
  await card(page).locator('.card-body').evaluate((body) => { body.scrollTop = 120; });
  // Safari gives no focus to a button that a pointer clicks.
  await fold(page).press('Enter');
  // The focus is on the button that shows the card again.
  await expect(show(page)).toBeFocused();
  await expect(show(page)).toHaveAttribute('aria-expanded', 'false');
  expect(await seen(page)).toEqual(['app', 'FOLDER']);
  await expect(card(page).getByRole('button')).toHaveCount(1);
  const line = await card(page).boundingBox();
  expect(line.height).toBeLessThan(48);
  expect(line.width).toBeLessThan(whole.width);
  expect([line.x + line.width, line.y]).toEqual([whole.x + whole.width, whole.y]);
  expect([await camera(page), await state(page)]).toEqual(before);
  await page.keyboard.press('Enter');
  await expect(fold(page)).toBeFocused();
  expect(await card(page).boundingBox()).toEqual(whole);
  expect(await top(page)).toBe(120);
  expect([await camera(page), await state(page)]).toEqual(before);
  expect(await watched.all()).toEqual([]);
});

test('a click on another box behind the card keeps the card folded, and the map stays', async ({ page }) => {
  await open(page, pages().cycles, 'sel=js-folder:app');
  await card(page).locator('.card-body').evaluate((body) => { body.scrollTop = 120; });
  await fold(page).click();
  const before = await camera(page);
  // This box was behind the card.
  await box(page, 'js-folder:lib').click({ position: { x: 60, y: 12 } });
  expect(await seen(page)).toEqual(['lib', 'FOLDER']);
  await expect(box(page, 'js-folder:lib')).toHaveClass(/selected/);
  expect(await camera(page)).toEqual(before);
  await expect(card(page)).toHaveAttribute('aria-label', 'Card of lib');
  // The new card starts at its top, and its box is not under it.
  await show(page).click();
  expect(await top(page)).toBe(0);
  await expect(card(page).locator('.about')).toBeVisible();
  const [own, shape] = [await card(page).boundingBox(), await box(page, 'js-folder:lib').locator('.shape').first().boundingBox()];
  expect(shape.x + shape.width).toBeLessThanOrEqual(own.x);
});

test('Close, Escape and an empty click end the selection; the next card is not folded', async ({ page }) => {
  await open(page, pages().cycles);
  const ends = {
    Escape: () => page.keyboard.press('Escape'),
    empty: async () => {
      const stage = await page.locator('#stage').boundingBox();
      await page.mouse.click(stage.x + 6, stage.y + 6);
    },
    Close: async () => {
      await show(page).click();
      await button(page, 'Close').click();
    },
  };
  for (const [name, end] of Object.entries(ends)) {
    await box(page, 'js-file:proxy.ts').click();
    await fold(page).click();
    await end();
    await expect(card(page), name).toBeHidden();
    expect(await page.evaluate(() => window.location.hash)).not.toContain('sel=');
    await box(page, 'js-file:proxy.ts').click();
    await expect(fold(page), name).toBeVisible();
    await page.keyboard.press('Escape');
  }
  // A new visit of the same address has the complete card.
  await box(page, 'js-file:proxy.ts').click();
  await fold(page).click();
  await page.reload();
  await expect(fold(page)).toBeVisible();
});

test('the large card has no button to fold, and the small one has it again', async ({ page }) => {
  await open(page, pages().cycles, 'sel=js-folder:app');
  await button(page, 'Make the card larger').click();
  await expect(fold(page)).toBeHidden();
  await page.keyboard.press('Escape');
  await expect(fold(page)).toBeVisible();
});

test('a followed address keeps its lights and its numbers under the folded card', async ({ page }) => {
  await open(page, pages().cycles, `follow=${encode('/repairs/new')}`);
  const before = [await camera(page), await state(page)];
  await fold(page).click();
  expect(await seen(page)).toEqual(['/repairs/new', 'ADDRESS OF BIKE-WORKSHOP']);
  expect([await camera(page), await state(page)]).toEqual(before);
  // Fit uses the complete width of the stage.
  const middle = () => page.evaluate(() => {
    const all = [...document.querySelectorAll('#map .box.on-way .shape')].map((node) => node.getBoundingClientRect());
    return (Math.min(...all.map((r) => r.left)) + Math.max(...all.map((r) => r.right))) / 2;
  });
  const left = await middle();
  await page.locator('#fit').click();
  expect(await middle()).toBeGreaterThan(left + 100);
  await show(page).click();
  await expect(card(page).locator('.way-step').first()).toBeVisible();
  await fold(page).click();
  await page.keyboard.press('Escape');
  await expect(page.locator('#map.follows')).toHaveCount(0);
});

// D1076: a word is cut only in a line that has no more room.
test('a short name and its kind are complete; a long line is cut, and the name has more room', async ({ page }) => {
  const line = () => card(page).evaluate((node) => {
    const [name, kind] = ['h2', '.kind'].map((own) => node.querySelector(own));
    const cut = (own) => own.scrollWidth > own.clientWidth;
    const wide = (own) => own.getBoundingClientRect().width;
    return { name: cut(name), kind: cut(kind), more: wide(name) > wide(kind), dots: getComputedStyle(name).textOverflow + getComputedStyle(kind).textOverflow, width: wide(node), height: node.offsetHeight };
  });
  const long = (own) => card(page).locator(own).evaluate((node) => { node.append(' and-many-more-words that-have-no-room-in-one-line'); });
  const whole = { name: false, kind: false };
  const folder = 'sel=js-folder:app';
  const way = `follow=${encode('/repairs/new')}`;
  for (const [position, longer, expected] of [
    [folder, [], whole], ['sel=js-folder:lib', [], whole], ['sel=js-file:app/bikes/page.tsx', [], whole], ['sel=database:postgresql', [], whole], [way, [], whole],
    [folder, ['h2'], { name: true, kind: false }],
    [folder, ['.kind'], { name: false, kind: true }],
    [way, ['h2'], { name: true, kind: true, more: true }],
    [way, ['h2', '.kind'], { name: true, kind: true, more: true }],
  ]) {
    for (const size of [{ width: 1440, height: 900 }, { width: 390, height: 844 }]) {
      const words = `${position} ${longer} ${size.width}`;
      await page.setViewportSize(size);
      // A new visit: another position alone keeps the card folded.
      await page.goto('about:blank');
      await open(page, pages().cycles, position);
      for (const own of longer) await long(own);
      await fold(page).click();
      const found = await line();
      expect(found, words).toMatchObject({ ...expected, dots: 'ellipsisellipsis' });
      expect(found.width, words).toBeLessThanOrEqual(position === way ? Math.min(380, size.width - 20) : 380);
      if (longer.length > 0) expect(found.width, words).toBeGreaterThan(365);
      expect(found.height, words).toBeLessThan(48);
    }
  }
});

test('in a window of 390 px the line of an address is at the bottom, and the way shows', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await open(page, pages().cycles, `follow=${encode('/repairs/new')}`);
  const before = await camera(page);
  await fold(page).click();
  const line = await card(page).boundingBox();
  expect(line.x).toBeGreaterThanOrEqual(0);
  expect(line.x + line.width).toBeLessThanOrEqual(390);
  expect(line.y).toBeGreaterThan(700);
  expect(line.y + line.height).toBeLessThanOrEqual(844);
  expect(await camera(page)).toEqual(before);
  await show(page).click();
  expect((await card(page).boundingBox()).y).toBeLessThan(500);
});

test('the card of a page and of its folder follow the address of the page', async ({ page }) => {
  const watched = await watch(page, pages().cycles);
  // The card of a file is on the picture of its folder, which has each step and stays open (33i).
  const ways = { 'js-folder:app/bikes': '#follow=/bikes', 'js-file:app/bikes/page.tsx': '#open=js-folder:app/bikes&follow=/bikes' };
  for (const [part, address] of Object.entries(ways)) {
    await open(page, pages().cycles, `sel=${part}`);
    await button(page, 'Follow /bikes').click();
    await expect(page.locator('#map.follows')).toHaveCount(1);
    expect(await page.evaluate(() => window.location.hash), part).toBe(address);
    await expect(card(page).locator('h2')).toHaveText('/bikes');
  }
  // Two addresses: a button for each one.
  await open(page, pages().cycles, 'sel=js-folder:app/bikes');
  await expect(card(page).locator('.entry button.entry-label')).toHaveText(['Follow /bikes', 'Follow /bikes/[id]']);
  expect(await watched.all()).toEqual([]);
});

test('each button Follow has a way, in each framework that the map can follow', async ({ page }) => {
  for (const [name, app] of [['cycles', 'js-app:.'], ['workshop', 'php-app:.'], ['theatre', 'php-app:.'], ['desk', 'crate:library-desk']]) {
    const { ways, now } = snapshot(pages()[name]);
    expect(ways, name).toBeTruthy();
    expect(now.parts.some((part) => part.name === app), name).toBe(true);
    await open(page, pages()[name], `sel=${app}`);
    const all = card(page).locator('button.entry-label');
    const count = await all.count();
    expect(count, name).toBeGreaterThan(2);
    for (let at = 0; at < count; at += 1) {
      const words = await all.nth(at).textContent();
      expect(words).toMatch(/^Follow (?!ANY )/);
      await all.nth(at).click();
      await expect(page.locator('#map.follows'), `${name} ${words}`).toHaveCount(1);
      expect(words, name).toContain((await card(page).locator('h2').textContent()).split(' ').at(-1));
      await page.goBack();
      await expect(page.locator('#map.follows')).toHaveCount(0);
    }
  }
});

test('in All routes the URL has the line of a link, and the name of its file is quiet', async ({ page }) => {
  await open(page, pages().cycles, 'sel=js-folder:app');
  const line = (own) => own.evaluate((node) => getComputedStyle(node).textDecorationLine);
  const row = card(page).locator('.routes .route', { hasText: '/api/bikes' });
  expect(await line(row.locator('.route-url'))).toBe('underline');
  await expect(row).toHaveText('/api/bikes GET');
  expect(await line(row.locator('.route-method'))).toBe('none');
  expect(await line(card(page).locator('.routes .owner').first())).toBe('none');
  await row.click();
  await expect(page.locator('#map.follows')).toHaveCount(1);
  // A URL with no way to follow has no line.
  await open(page, pages().stock, 'view=impact&sel=go-package:internal/clock');
  expect(await line(card(page).locator('.to-check .route-url').first())).toBe('none');
});
