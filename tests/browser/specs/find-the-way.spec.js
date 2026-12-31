// A person finds the way of an address (35a): from the card of the App, of
// a controller and of its folder in one click, from the first picture in
// two, and from "Addresses to check".

const { test, expect } = require('../support/test');
const { pages, watch, open, encode } = require('../support/page');

const APP = 'sel=php-app:.';
const CONTROLLERS = 'php-folder:src/Controller';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const card = (page) => page.locator('.card');
const address = (page, label) => card(page).getByRole('button', { name: `Follow ${label.replace(/^ANY /, '')}`, exact: true });
const field = (page) => card(page).getByRole('textbox', { name: 'Paste or type a URL' });
const follows = async (page, label, folder = '') => {
  await expect(page.locator('#map.follows')).toHaveCount(1);
  expect(await page.evaluate(() => window.location.hash)).toBe(`#${folder}follow=${encode(label)}`);
};

test('the card of the App: one click on an address follows it, and its place stays a place', async ({ page }) => {
  const watched = await watch(page, pages().workshop);
  await open(page, pages().workshop, APP);
  const row = card(page).locator('.entry', { has: page.getByRole('button', { name: 'Follow /repairs/{id}/close', exact: true }) });
  await expect(row.locator('.entry-place .place')).toHaveText(/RepairsController\.php:\d+$/);
  // The file is on its own line, with no dot before it.
  await expect(row.locator('.entry-place .owner')).toHaveText('PHP file RepairsController.php');
  await expect(row).not.toContainText('·');
  await expect(row.locator('.entry-place button.entry-label')).toHaveCount(0);
  await address(page, 'ANY /repairs/{id}/close').click();
  await follows(page, 'ANY /repairs/{id}/close');
  await expect(card(page).locator('h2')).toHaveText('/repairs/{id}/close');
  // Back returns to the card of the App.
  await page.goBack();
  await expect(card(page).locator('h2')).toHaveText('bike-workshop');
  expect(await watched.all()).toEqual([]);
});

test('the card of the App has the field above its addresses, also for the keyboard', async ({ page }) => {
  await open(page, pages().workshop, APP);
  const rows = card(page).locator('.entry');
  const all = await rows.count();
  await expect(card(page).locator('.entries .count-chip')).toHaveText(String(all));
  const top = async (own) => (await own.boundingBox()).y;
  expect(await top(field(page))).toBeLessThan(await top(rows.first()));
  await field(page).focus();
  await page.keyboard.type('/none');
  await expect(card(page).locator('.none-here').first()).toHaveText('No route of this app has this URL.');
  await expect(card(page).locator('.entries .count-chip')).toHaveText('0');
  // Enter does nothing while no address or more than one is left.
  await page.keyboard.press('Enter');
  await field(page).fill('/repairs');
  await page.keyboard.press('Enter');
  await expect(page.locator('#map.follows')).toHaveCount(0);
  await field(page).fill('https://bikes.example/repairs/42/close?x=1');
  await expect(rows).toHaveCount(1);
  await page.keyboard.press('Enter');
  await follows(page, 'ANY /repairs/{id}/close');
  await expect(card(page).getByRole('button', { name: 'Close' })).toBeFocused();
});

test('Enter on an address of the card follows it', async ({ page }) => {
  await open(page, pages().workshop, APP);
  // Safari has no Tab to a button in its first settings.
  await card(page).locator('button.entry-label').first().focus();
  await page.keyboard.press('Enter');
  await follows(page, await card(page).locator('h2').textContent().then((path) => `ANY ${path}`));
  await expect(card(page).getByRole('button', { name: 'Close' })).toBeFocused();
});

test('a controller and its folder: one click on an address follows it', async ({ page }) => {
  // An open folder that has the way stays open (33i).
  for (const [position, folder] of [[`sel=${CONTROLLERS}`, ''], [`open=${CONTROLLERS}&sel=php-file:src/Controller/RepairsController.php`, `open=${CONTROLLERS}&`]]) {
    await open(page, pages().workshop, position);
    await address(page, 'ANY /repairs/add').click();
    await follows(page, 'ANY /repairs/add', folder);
  }
});

test('the box of the routes has the green mark; a box that opens no list of all routes has none', async ({ page }) => {
  const marks = page.locator('#map .box span.inside');
  await open(page, pages().workshop);
  await expect(marks).toHaveText(['13 URLs›']);
  await expect(box(page, 'route-file:config/routes.php').locator('.summary')).toHaveText('5 under /repairs');
  await expect(box(page, 'route-file:config/routes.php').locator('span.inside')).toHaveCount(1);
  await open(page, pages().theatre);
  await expect(marks).toHaveText([/^\d+ URLs›$/]);
  // One URL has the word for one.
  await open(page, pages().library);
  await expect(marks).toHaveText(['1 URL›']);
  await marks.click();
  await expect(card(page).locator('.routes h3')).toContainText('All routes');
  // Rails has no list of all routes yet: no mark, on no box.
  await open(page, pages().railsRoutes, 'open=ruby-folder:app/controllers');
  await expect(page.locator('#map .box').first()).toBeVisible();
  await expect(marks).toHaveCount(0);
});

// D1071: the file of the routes does not have the number of the whole app.
test('each place with routes shows its own number, and the list has all', async ({ page }) => {
  await open(page, pages().seeds);
  const routes = box(page, 'route-file:config/routes.php');
  await expect(routes.locator('.inside')).toHaveText('10 URLs›');
  await expect(page.locator('#map .box', { hasText: 'plugins' })).toContainText('1 URL');
  await routes.locator('.inside').click();
  await expect(card(page).locator('.routes .count-chip')).toHaveText('11');
  await expect(card(page).locator('.routes .route-hint').first()).toHaveText('routes.php has 10 of them. 1 is in another file.');
  await open(page, pages().workshop);
  await box(page, 'route-file:config/routes.php').locator('.inside').click();
  await expect(card(page).locator('.routes')).not.toContainText('of them');
});

test('from the first picture to the way of an address in two clicks', async ({ page }) => {
  await open(page, pages().workshop);
  await box(page, 'route-file:config/routes.php').locator('.inside').click();
  await card(page).locator('.route', { hasText: '/bikes/{id}' }).click();
  await follows(page, 'ANY /bikes/{id}');
  // The same with the keyboard.
  await open(page, pages().workshop);
  await box(page, 'route-file:config/routes.php').press('Enter');
  await field(page).fill('/bikes/7');
  await field(page).press('Enter');
  await follows(page, 'ANY /bikes/{id}');
});

test('an address to check follows too, in the views Impact and Change', async ({ page }) => {
  for (const view of ['impact', 'change']) {
    await open(page, pages().reading, `view=${view}&sel=template-folder:templates/element`);
    const row = card(page).locator('.to-check .route').first();
    await expect(row).toHaveAttribute('title', 'Follow this address');
    await row.click();
    await expect(page.locator('#map.follows')).toHaveCount(1);
    await expect(card(page)).toHaveAttribute('aria-label', /^Card of the address /);
  }
});

test('an app whose addresses the map cannot follow keeps its rows as text', async ({ page }) => {
  await open(page, pages().railsRoutes, 'open=ruby-folder:app/controllers&sel=ruby-file:app/controllers/patients_controller.rb');
  await expect(card(page).locator('.entry-label').first()).toBeVisible();
  await expect(card(page).locator('button.entry-label')).toHaveCount(0);
  await expect(field(page)).toHaveCount(0);
});

test('a Rust app: the field and each row of its card follow an address, and the box of the routes has the green mark', async ({ page }) => {
  await open(page, pages().desk);
  const mark = page.locator('#map .box .inside', { hasText: 'URL' });
  await expect(mark).toHaveText([/^\d+ URLs in \d+ files›$/]);
  await mark.click();
  await expect(card(page).locator('h2')).toHaveText('library-desk');
  await expect(field(page)).toBeVisible();
  for (const part of ['crate:library-desk', 'module:library-desk::books']) {
    await open(page, pages().desk, `sel=${part}`);
    await address(page, 'GET /books/{id}').click();
    await follows(page, 'GET /books/{id}');
  }
  await open(page, pages().desk, 'sel=crate:library-desk');
  await field(page).fill('https://desk.example/books/7');
  await field(page).press('Enter');
  await follows(page, 'GET /books/{id}');
  await open(page, pages().desk, 'view=impact&sel=module:library-desk::clock');
  await expect(card(page).locator('.to-check .route').first()).toHaveAttribute('title', 'Follow this address');
});

// The map does not have the way of an address for Go yet.
for (const [name, app, answers, from] of [
  ['stock', 'go-module:.', 'go-package:cmd/desk', 'go-package:internal/clock'],
]) {
  test(`the page of ${name} promises no way: no field, no mark, and a row of the list selects its code`, async ({ page }) => {
    const watched = await watch(page, pages()[name]);
    for (const part of [app, answers]) {
      await open(page, pages()[name], `sel=${part}`);
      await expect(card(page).locator('.entry-label').first()).toBeVisible();
      await expect(card(page).locator('button.entry-label')).toHaveCount(0);
      await expect(field(page)).toHaveCount(0);
      await expect(page.locator('#map .l4 .inside', { hasText: 'URL' })).toHaveCount(0);
    }
    await open(page, pages()[name], `view=impact&sel=${from}`);
    const row = card(page).locator('.to-check .route').first();
    await expect(row).toHaveAttribute('title', /^Select /);
    await row.click();
    await expect(page.locator('#map.follows')).toHaveCount(0);
    await expect(card(page).locator('h2')).not.toContainText('clock');
    expect(await watched.all()).toEqual([]);
  });
}

test('the routes of a plugin: the request has a line to its folder, and only the line of the address stays', async ({ page }) => {
  const lines = page.locator('#map .request');
  const shown = (list) => list.evaluateAll((all) => all.map((line) => getComputedStyle(line).display !== 'none'));
  await open(page, pages().packets);
  await expect(lines).toHaveCount(2);
  await expect(lines.locator('.line-word')).toHaveText(['request', 'request']);
  for (const [address, own] of [['/seeds/packets', [false, true]], ['/garden-beds/edit', [true, false]]]) {
    await open(page, pages().packets);
    await box(page, 'route-file:config/routes.php').locator('.inside').click();
    await card(page).locator('.route', { hasText: address }).first().click();
    await expect(page.locator('#map.follows')).toHaveCount(1);
    expect(await shown(lines), address).toEqual(own);
  }
});
