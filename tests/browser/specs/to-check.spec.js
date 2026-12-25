// The addresses to check (33a, "What a change means"): the card of a
// changed file and of a selected one names the routes that use it, and the
// boxes of the path say how many.

const { test, expect } = require('@playwright/test');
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

test('a class that each route can use has one sentence, and its routes stay closed', async ({ page }) => {
  await at(page, 'view=impact&open=php-folder:src/Service&sel=php-file:src/Service/Money.php');
  await expect(section(page).locator('.route-hint')).toHaveText('Many routes can use it; the code does not say which.');
  await expect(section(page).locator('.count-chip')).toHaveCount(0);
  await expect(section(page).locator('.route').first()).toBeHidden();
  await section(page).locator('summary').click();
  await expect(section(page).locator('.route').first()).toBeVisible();
});

test('an app whose requests the map does not follow says so one time, and not on a part with its own routes', async ({ page }) => {
  const show = (folder, file, view) => open(page, pages().railsRoutes, `view=${view}&open=ruby-folder:app/${folder}&sel=ruby-file:app/${folder}/${file}`);
  await show('models', 'note.rb', 'impact');
  await expect(section(page)).toContainText('The map does not know the addresses for this framework yet.');
  await show('controllers', 'notes_controller.rb', 'impact');
  await expect(section(page)).toHaveCount(0);
  await show('models', 'note.rb', 'change');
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

// The place of a package is one of its files, also when that file did not
// change (D924).
test('a changed folder names only the addresses of the file that changed', async ({ page }) => {
  await open(page, pages().stored, 'view=change&sel=go-package:internal/store');
  await expect(section(page).locator('.route-hint')).toContainText('Each of these routes can use store/db.go.');
  await expect(section(page).locator('.count-chip')).toHaveText('2 of 16 routes');
  expect(await addresses(page)).toEqual(['/admin/export/{table} GET', '/tools/{id} POST']);
  await expect(box(page, 'go-package:internal/store').locator('.route-count')).toHaveText('2 of 16 routes');
});
