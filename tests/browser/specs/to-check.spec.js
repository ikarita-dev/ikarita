// The addresses to check (33a, "What a change means"): the card of a
// changed file and of a selected one names the routes that use it, and the
// boxes of the path say how many.

const { test, expect } = require('../support/test');
const { pages, open } = require('../support/page');

const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const at = (page, position) => open(page, `${pages().reading}`, position);
const section = (page) => page.locator('.card .to-check');
const addresses = (page) => section(page).locator('.route > span:first-child').allTextContents();
const ELEMENT = 'template-folder:templates/element';

test('a changed template: the card names each address that shows it, and the file', async ({ page }) => {
  await at(page, `view=change&sel=${ELEMENT}`);
  await expect(section(page).locator('h3')).toContainText('Addresses to check');
  await expect(section(page).locator('.count-chip')).toHaveText('3 of 9 routes');
  await expect(section(page).locator('.route-hint')).toHaveText('Each of these routes uses loans.php.');
  expect(await addresses(page)).toEqual(['/books/{id}', '/books/{id}/lend', '/members/{id}']);
  await expect(section(page).locator('.route-page').first()).toHaveText('Books/view.php');
  // The mark is a sign on the box, and complete words on the card.
  await expect(page.locator('.card .card-marks')).toHaveText('~ changed');
  // The name of the file selects the file, a row follows its address (35a).
  await section(page).locator('.route-group .owner').first().click();
  await expect(page.locator('.card h2')).toHaveText('BooksController.php');
});

test('the boxes of the path have one number, and no other box has one', async ({ page }) => {
  await at(page, 'view=change');
  const count = (part) => box(page, part).locator('.route-count');
  await expect(count(ELEMENT)).toHaveText('3 of 9 routes');
  await expect(count('template-folder:templates/layout')).toHaveText('7 of 9 routes');
  await expect(count('template-folder:templates/Books')).toHaveText('4 of 9 routes');
  await expect(count('php-folder:src/Controller')).toHaveText('8 of 9 routes');
  await expect(box(page, ELEMENT)).toHaveAttribute('aria-label', /, ~ changed, 3 of 9 routes$/);
  await expect(box(page, 'database:mysql').locator('.route-count')).toHaveCount(0);
  await expect(page.locator('#map .open-folder .route-count, #map .path-box .route-count')).toHaveCount(0);
  expect(await page.locator('#map .box').evaluateAll((all) => all.every((item) => item.querySelectorAll('.route-count').length < 2))).toBe(true);
  // The numbers leave with the view.
  await page.getByRole('tab', { name: 'Structure' }).click();
  await expect(page.locator('#map .route-count')).toHaveCount(0);
  await expect(box(page, ELEMENT)).toHaveAttribute('aria-label', /element$/);
});

for (const [width, height] of [[1440, 900], [1024, 768]]) {
  test(`a mark never cuts a name, at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height });
    const room = () => page.locator('#map .item .label').evaluateAll((all) => all.map((label) => {
      const name = label.closest('.box').dataset.part;
      return [name, label.scrollWidth > label.clientWidth + 1, label.clientWidth, Boolean(label.closest('.box.marked'))];
    }));
    await at(page, 'view=structure');
    const before = new Map((await room()).map(([name, ...rest]) => [name, rest]));
    await page.getByRole('tab', { name: 'Change' }).click();
    const after = await room();
    expect(after.filter(([, , , marked]) => marked).length).toBeGreaterThan(4);
    for (const [name, cut, own] of after) {
      if (!before.get(name)[0]) expect(cut, name).toBe(false);
      else expect(own, name).toBeGreaterThanOrEqual(before.get(name)[1]);
    }
    // A mark of a small box is its sign; a number that does not fit is not cut.
    const signs = await page.locator('#map .item:not(.quiet-box) .mark-word:visible').allTextContents();
    expect(signs.every((sign) => sign.length === 1)).toBe(true);
    expect(await page.locator('#map .item .route-count').evaluateAll((all) => all.every((node) => {
      const [own, line] = [node, node.parentElement].map((item) => item.getBoundingClientRect());
      return own.top >= line.bottom - 1 || own.right <= line.right + 1;
    }))).toBe(true);
    // Beside the button of a large box too.
    expect(await page.locator('#map .badges .route-count').evaluateAll((all) => all.length > 0
      && all.every((node) => node.offsetWidth <= node.parentElement.clientWidth))).toBe(true);
  });
}

test('the view Impact has the same list before a change', async ({ page }) => {
  await at(page, 'view=impact&open=php-folder:src/Model/Table&sel=php-file:src/Model/Table/LoansTable.php');
  expect(await addresses(page)).toEqual(['/admin/reports', '/books/{id}', '/books/{id}/lend', '/members/{id}']);
  await expect(section(page).locator('.route-hint')).toHaveText('Each of these routes uses it.');
  await expect(box(page, 'php-file:src/Model/Table/LoansTable.php').locator('.route-count')).toHaveText('4 of 9 routes');
  await at(page, `view=impact&sel=${ELEMENT}`);
  await expect(section(page).locator('.route-hint')).toHaveText('Each of these routes uses a file of this folder.');
  await at(page, `sel=${ELEMENT}`);
  await expect(section(page)).toHaveCount(0);
});

test('the approximate addresses are in one closed row at the end, and no number counts them', async ({ page }) => {
  const part = 'ruby-file:app/models/fitted_part.rb';
  await open(page, pages().bikes, `view=impact&open=ruby-folder:app/models&sel=${part}`);
  const all = await section(page).locator('.count-chip').textContent();
  expect(all).toMatch(/^5 of \d+ routes$/);
  await expect(box(page, part).locator('.route-count')).toHaveText(all);
  const closed = section(page).locator('details');
  await expect(closed).toHaveCount(1);
  await expect(closed.locator('summary')).toHaveText('+1 approximate: the code does not say it for sure');
  const row = closed.locator('.route', { hasText: '/repairs/:repair_id/invoice' });
  await expect(row).toBeHidden();
  await expect(section(page).locator('.route:visible')).not.toHaveCount(0);
  await expect(section(page).locator('.route-hint')).toContainText('Each of these routes');
  await closed.locator('summary').click();
  await expect(row).toBeVisible();
  // The heading of the row says it, so no address repeats it.
  await expect(section(page).locator('.route', { hasText: 'approximate' })).toHaveCount(0);
});

test('with no exact address the row is open, and the number says approximate', async ({ page }) => {
  await at(page, 'view=impact&open=php-folder:src/Service&sel=php-file:src/Service/Money.php');
  await expect(section(page).locator('.route-hint')).toHaveText('The map found no route that uses it for sure.');
  const words = await section(page).locator('.count-chip').textContent();
  expect(words).toMatch(/^\d+ approximate$/);
  await expect(box(page, 'php-file:src/Service/Money.php').locator('.route-count')).toHaveText(words);
  await expect(section(page).locator('summary').first()).toHaveText(`${words}: the code does not say it for sure`);
  await expect(section(page).locator('.route').first()).toBeVisible();
});

test('an app whose requests the map does not follow says so one time, and not on a part with its own routes', async ({ page }) => {
  const show = (folder, file, view) => open(page, pages().notFollowed, `view=${view}&open=${folder}&sel=python-file:${file}`);
  await show('python-folder:app', 'app/models.py', 'impact');
  await expect(section(page)).toContainText('The map does not know the addresses for this framework yet.');
  await show('python-folder:app/main', 'app/main/routes.py', 'impact');
  await expect(section(page)).toHaveCount(0);
  await show('python-folder:app', 'app/models.py', 'change');
  await expect(section(page)).toHaveCount(0);
});

test('the list of a table says what it can miss; a template and a controller do not', async ({ page }) => {
  const words = 'An address that uses it only through an association of another table is not in this list.';
  for (const view of ['impact', 'change']) {
    await at(page, `view=${view}&open=php-folder:src/Model/Table&sel=php-file:src/Model/Table/LoansTable.php`);
    await expect(section(page).locator('.not-in-list')).toHaveText(words);
    expect(await section(page).evaluate((node) => node.lastElementChild.className)).toBe('not-in-list');
  }
  for (const position of [`sel=${ELEMENT}`, 'open=php-folder:src/Controller&sel=php-file:src/Controller/BooksController.php']) {
    await at(page, `view=impact&${position}`);
    await expect(section(page).locator('.route').first()).toBeVisible();
    await expect(section(page).locator('.not-in-list')).toHaveCount(0);
  }
});

test('the view Change shows a changed folder and file that a full frame hides, and no other box moves', async ({ page }) => {
  const area = box(page, 'template-folder:templates/Area27');
  const row = (name) => page.locator('#map .frame-row', { hasText: name });
  const places = () => page.locator('#map .box').evaluateAll((all) => all.map((item) => [item.dataset.part, item.getAttribute('transform')]));
  await open(page, pages().crowded, 'view=structure');
  await expect(area).toHaveCount(0);
  await expect(row('part27.ini')).toHaveCount(0);
  const before = new Map(await places());
  await page.getByRole('tab', { name: 'Change' }).click();
  await expect(area).toHaveClass(/m-changed/);
  await expect(row('part27.ini').locator('.row-sign')).toHaveText('~');
  await expect(page.locator('#map .row-sign')).toHaveCount(1);
  const after = new Map(await places());
  const gone = [...before.keys()].filter((name) => !after.has(name));
  expect(gone).toHaveLength(1);
  for (const [name, place] of after) expect(place, name).toBe(before.get(name) || before.get(gone[0]));
  // The selection and the way back.
  await area.click();
  await expect(page.locator('.card h2')).toHaveText('Area27');
  await page.getByRole('tab', { name: 'Structure' }).click();
  await expect(area).toHaveCount(0);
  expect(await places()).toEqual([...before]);
});

// An app whose folders are its addresses (33g): one row for each address.
const next = (page, position, name = 'cycles') => open(page, pages()[name], position);
const rows = async (page) => (await section(page).locator('.route').allInnerTexts()).map((row) => row.split(/\s*\n+\s*/).filter(Boolean).join(' '));

test('Next.js: a piece, a layout and the code before the routes name their addresses', async ({ page }) => {
  await next(page, 'view=impact&open=js-folder:components&sel=js-file:components/repair-status.tsx');
  await expect(section(page).locator('.count-chip')).toHaveText('4 of 12 routes');
  expect(await rows(page)).toEqual(['/ page', '/bikes/[id] page', '/repairs page', '/repairs/[id] page']);
  await expect(section(page).locator('.not-in-list')).toHaveText('An address that uses it only through a URL that the code makes from a variable, a rewrite or a job is not in this list.');
  // The code of the browser that calls an address leads to its code.
  await next(page, 'view=impact&open=js-folder:db&sel=js-file:db/bikes.ts');
  expect(await rows(page)).toEqual(['/api/bikes GET', '/bikes page', '/bikes/[id] page', '/repairs/new page']);
  await next(page, 'view=impact&sel=js-file:proxy.ts');
  await expect(section(page).locator('.count-chip')).toHaveText('8 of 12 routes');
  await next(page, 'view=impact&open=js-folder:app&sel=js-file:app/layout.tsx');
  await expect(section(page).locator('.count-chip')).toHaveText('10 of 12 routes');
  // All addresses are one row; a click shows them.
  await next(page, 'view=impact&sel=js-folder:db');
  await expect(section(page).locator('.route-hint')).toHaveText('Each route of the app uses a file of this folder.');
  expect(await rows(page)).toEqual(['Every address 12 routes']);
  await section(page).locator('.route').click();
  await expect(section(page).locator('.route')).toHaveCount(12);
  await section(page).locator('.route', { hasText: '/login' }).click();
  // A click follows the address (35c).
  await expect(page.locator('.card h2')).toHaveText('/login');
});

test('Next.js: a long list says a folder one time, and a row keeps its address under a mark', async ({ page }) => {
  await next(page, 'view=impact&open=js-folder:components&sel=js-file:components/price.tsx', 'paid');
  await expect(section(page).locator('.count-chip')).toHaveText('21 of 32 routes');
  expect(await rows(page)).toEqual(['/invoices/[id] page', '/stock/… 20 routes']);
  await next(page, 'view=impact&sel=js-folder:lib');
  await expect(box(page, 'js-folder:app/login').locator('.item-text')).toBeVisible();
  await expect(box(page, 'js-folder:app/login').locator('.route-count')).toHaveCount(0);
});

test('Next.js: a change counts only the files that changed, not the first file of their folder', async ({ page }) => {
  await next(page, 'view=change&sel=js-folder:lib', 'paid');
  await expect(section(page).locator('.route-hint')).toHaveText('Each of these routes uses payments.ts.');
  expect(await rows(page)).toEqual(['/api/payments POST', '/invoices/[id] page']);
  await next(page, 'view=change&sel=js-folder:app/api', 'paid');
  expect(await rows(page)).toEqual(['/api/payments POST']);
});

// The place of a package is one of its files, also when that file did not
// change (D924).
test('a changed folder names only the addresses of the file that changed', async ({ page }) => {
  await open(page, pages().stored, 'view=change&sel=go-package:internal/store');
  await expect(section(page).locator('.route-hint')).toContainText('Each of these routes can use store/db.go.');
  await expect(section(page).locator('.count-chip')).toHaveText('2 of 16 routes');
  expect(await addresses(page)).toEqual(['/admin/export/{table} GET', '/tools/{id} POST']);
  await expect(box(page, 'go-package:internal/store').locator('.route-count')).toHaveText('2 of 16 routes');
});
