// The two links of a row with an address (12e, D1171): the address is the
// clear one and follows the address, and its file is a quiet one and opens the
// code. On a phone too, where nothing is below the two buttons of the card.

const { test, expect } = require('../support/test');
const { pages, open } = require('../support/page');
const { openPhone, ready } = require('../support/phone');

const PHONE = { viewport: { width: 390, height: 844 }, hasTouch: true };
const CONTROLLERS = 'php-folder:app/Http/Controllers';
const GITHUB = 'https://github.com/';

test.use({ offline: false });

const card = (page) => page.locator('#stage > .card');
const look = (node) => node.evaluate((own) => {
  const { color, textDecorationLine: line, cursor } = getComputedStyle(own);
  // A link shows the hand by itself: WebKit gives `auto` for it.
  return { color, line, cursor: own.matches('a[href]') && cursor === 'auto' ? 'pointer' : cursor };
});
const row = (page, at = 0) => {
  const entry = card(page).locator('.entry').nth(at);
  return { entry, address: entry.locator('.entry-label'), file: entry.locator('.entry-place .place') };
};
const follows = (page) => expect(page.locator('#map.follows')).toHaveCount(1);

// Does `act`, which opens the code in a new tab, and gives the address there.
async function opened(page, act) {
  await page.context().route(`${GITHUB}**`, (route) => route.fulfill({ body: 'the code', contentType: 'text/plain' }));
  const [tab] = await Promise.all([page.waitForEvent('popup'), act()]);
  await tab.waitForLoadState();
  const url = tab.url();
  await tab.close();
  return url;
}

test('the address looks like a link, and its file only under the mouse or with the focus', async ({ page }) => {
  await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
  const { address, file } = row(page);
  await expect(address).toHaveAttribute('title', 'Follow this address');
  await expect(address).toHaveAccessibleName(/^Follow (GET|POST|PUT|PATCH|DELETE)? ?\//);
  await expect(address).not.toContainText('Follow');
  const clear = await look(address);
  expect(clear).toMatchObject({ line: 'underline', cursor: 'pointer' });
  const quiet = await look(file);
  expect(quiet).toMatchObject({ line: 'none', cursor: 'pointer' });
  expect(quiet.color).not.toBe(clear.color);
  await file.hover();
  expect(await look(file)).toEqual({ ...quiet, line: 'underline' });
  await address.hover();
  expect((await look(file)).line).toBe('none');
  // The key makes the focus one of the keyboard.
  await page.keyboard.press('Shift');
  await file.focus();
  expect((await look(file)).line).toBe('underline');
});

test('a click on the file opens the code, and a click on the address follows it', async ({ page }) => {
  await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
  const { address, file } = row(page);
  const [path, line] = (await file.textContent()).split(':');
  const url = await opened(page, () => file.click());
  expect(url.startsWith(GITHUB) && url.endsWith(`/${path}#L${line}`), url).toBe(true);
  await expect(page.locator('#map.follows')).toHaveCount(0);
  await address.click();
  await follows(page);
});

test('a file that nothing can open is a text, also under the mouse', async ({ page }) => {
  await open(page, pages().workshop, 'sel=php-app:.');
  const { address, file } = row(page);
  expect((await look(address)).line).toBe('underline');
  expect(await file.evaluate((node) => node.localName)).toBe('span');
  await file.hover();
  expect(await look(file)).toMatchObject({ line: 'none', cursor: 'auto' });
});

test('an address with no way to follow is a text, and its file keeps the clear look', async ({ page }) => {
  await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
  const clear = await look(row(page).address);
  await openPhone(page, 'once-campfire', { hash: 'sel=ruby-folder:app/controllers' });
  const { address, file } = row(page);
  expect(await address.evaluate((node) => node.localName)).toBe('span');
  expect((await look(address)).line).toBe('none');
  expect(await look(file)).toEqual(clear);
});

test('the lists of addresses have the same two looks', async ({ page }) => {
  await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
  const clear = await look(row(page).address);
  const quiet = await look(row(page).entry.locator('.owner'));
  for (const [hash, list] of [['sel=route-file:routes', '.routes'], ['view=impact&sel=php-folder:app/Models', '.to-check']]) {
    await openPhone(page, 'laravel-io', { hash });
    const group = card(page).locator(`${list} .route-group`).first();
    expect(await look(group.locator('.route-url').first()), list).toEqual(clear);
    const owner = group.locator('.owner');
    expect(await look(owner), list).toEqual(quiet);
    await owner.hover();
    expect((await look(owner)).line, list).toBe('underline');
  }
  // No address of the group can be followed: the file is the only link.
  await openPhone(page, 'once-campfire', { hash: 'sel=route-file:config/routes.rb' });
  const group = card(page).locator('.routes .route-group').first();
  expect((await look(group.locator('.route-url').first())).line).toBe('none');
  expect(await look(group.locator('.owner'))).toEqual(clear);
});

test.describe('on a phone', () => {
  test.use(PHONE);

  test('the address and its file have 44 px each and do not cover each other', async ({ page }) => {
    await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
    await ready(page);
    // The areas to hit, and the lines of the texts.
    const rows = await card(page).locator('.entry').evaluateAll((all) => all.slice(0, 12).map((entry) => {
      const [address, file] = ['.entry-label', '.entry-place .place'].map((name) => entry.querySelector(name));
      const text = (node) => {
        const range = document.createRange();
        range.selectNodeContents(node);
        return range.getBoundingClientRect();
      };
      const [area, own] = [address, file].map((node) => node.getBoundingClientRect());
      const owner = entry.querySelector('.owner');
      return {
        heights: [area.height, own.height], free: own.top - area.bottom,
        top: text(address).top, bottom: text(file).bottom, near: text(owner || file).top - text(address).bottom,
      };
    }));
    expect(rows.length).toBe(12);
    rows.forEach(({ heights, free, bottom, near }, at) => {
      expect(Math.min(...heights), `row ${at}`).toBeGreaterThanOrEqual(43.9);
      expect(free, `row ${at}`).toBeGreaterThanOrEqual(-0.1);
      if (at + 1 < rows.length) expect(rows[at + 1].top - bottom, `row ${at}`).toBeGreaterThan(near * 2 + 10);
    });
  });

  test('a tap on the file opens the code, and a tap on the address follows it', async ({ page }) => {
    await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
    await ready(page);
    const { address, file } = row(page);
    await file.scrollIntoViewIfNeeded();
    expect(await opened(page, () => file.tap())).toMatch(/\.php#L\d+$/);
    await expect(page.locator('#map.follows')).toHaveCount(0);
    await address.tap();
    await follows(page);
  });

  test('the sign of each of the two buttons is in the middle', async ({ page }) => {
    await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
    await ready(page);
    for (const own of [card(page).locator('.card-size:not(.card-fold)'), card(page).locator('.card-buttons > :last-child')]) {
      const picture = [...await own.screenshot()];
      // How far the middle of the drawn sign is from the middle of the box.
      const [x, y] = await page.evaluate(async (bytes) => {
        const image = await createImageBitmap(new Blob([new Uint8Array(bytes)], { type: 'image/png' }));
        const { width, height } = image;
        const canvas = Object.assign(document.createElement('canvas'), { width, height }).getContext('2d');
        canvas.drawImage(image, 0, 0);
        const { data } = canvas.getImageData(0, 0, width, height);
        const EDGE = 5;
        const ground = (EDGE * width + EDGE) * 4;
        const drawn = [];
        for (let row = EDGE; row < height - EDGE; row += 1) {
          for (let column = EDGE; column < width - EDGE; column += 1) {
            const at = (row * width + column) * 4;
            if ([0, 1, 2].some((part) => Math.abs(data[at + part] - data[ground + part]) > 40)) drawn.push([column, row]);
          }
        }
        return [width, height].map((size, side) => {
          const all = drawn.map((point) => point[side]);
          return (Math.min(...all) + Math.max(...all) + 1 - size) / 2;
        });
      }, picture);
      expect(Math.abs(x)).toBeLessThanOrEqual(1);
      expect(Math.abs(y)).toBeLessThanOrEqual(3);
    }
  });

  test('nothing of a scrolled card is below its two buttons', async ({ page }) => {
    await openPhone(page, 'laravel-io', { hash: `sel=${CONTROLLERS}` });
    await ready(page);
    const top = () => card(page).evaluate((node) => {
      const { left, top: at, width } = node.getBoundingClientRect();
      const of = (x, y) => document.elementFromPoint(left + x, at + y);
      return {
        between: [...new Set([20, 34, 54].flatMap((y) => [30, width - 114, width - 56].map((x) => of(x, y).className)))],
        buttons: [of(width - 82, 30), of(width - 30, 30)].map((own) => own.closest('button')?.ariaLabel || own.closest('button')?.textContent),
      };
    });
    const { buttons } = await top();
    expect(buttons.every(Boolean)).toBe(true);
    await expect(card(page).locator('h2')).toBeInViewport();
    const list = card(page).locator('.entry').first();
    for (const more of [0, 9, 21]) {
      await list.evaluate((node, by) => {
        node.scrollIntoView({ block: 'start' });
        node.closest('.card-body').scrollTop += by;
      }, more);
      expect(await top()).toEqual({ between: ['card-content'], buttons });
    }
  });
});
