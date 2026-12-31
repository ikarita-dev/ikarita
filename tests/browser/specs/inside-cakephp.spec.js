// The picture of an open folder (33i) in a CakePHP app: the address of a row,
// the database and the three views.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, watch, open, goTo, shown } = require('../support/page');

const CONTROLLERS = 'php-folder:src/Controller';
const REPAIRS = 'php-file:src/Controller/RepairsController.php';
const DATABASE = 'database:mysql';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

for (const view of ['structure', 'change', 'impact']) {
  test(`the folder of the controllers opens from left to right in ${view}`, async ({ page }) => {
    const watched = await watch(page, pages().workshop);
    await open(page, pages().workshop, `view=${view}&open=${CONTROLLERS}`);
    await expect(box(page, 'route-file:config/routes.php')).toContainText('13 URLs');
    await expect(box(page, REPAIRS)).toContainText('/repairs +4');
    await expect(box(page, 'php-folder:src/Model')).toContainText('3 of 5 used here');
    const x = (part) => box(page, part).evaluate((node) => node.getBoundingClientRect().x);
    const all = [await x('route-file:config/routes.php'), await x(REPAIRS), await x('php-folder:src/Model')];
    expect(all).toEqual([...all].sort((a, b) => a - b));
    expect(await page.evaluate(inPage)).toEqual([]);
    expect(await watched.all()).toEqual([]);
  });
}

test('an address of a controller shows its way, and the database its tables', async ({ page }) => {
  await open(page, pages().workshop, `open=${CONTROLLERS}&sel=${REPAIRS}`);
  await page.locator('.card').getByRole('button', { name: 'Follow /repairs/{id}/close' }).click();
  await expect(page.locator('#map')).toHaveClass(/follows/);
  expect(await shown(page)).toMatchObject({ open: CONTROLLERS, sel: null });
  await expect(box(page, REPAIRS)).toHaveClass(/on-way/);
  await expect(box(page, DATABASE)).toHaveClass(/on-way/);
  await open(page, pages().workshop, `open=${CONTROLLERS}&sel=${DATABASE}`);
  await expect(page.locator('.card .tables .count-chip')).toHaveText('10');
});

test('the request enters at the file of the routes in its own folder, and at the class of a plugin', async ({ page }) => {
  const near = async (part) => {
    const to = await box(page, part).boundingBox();
    const word = await page.locator('#map').getByText('request', { exact: true }).boundingBox();
    expect(word.x).toBeLessThan(to.x);
  };
  await open(page, pages().workshop, 'open=config-folder:config');
  await near('route-file:config/routes.php');
  await open(page, pages().seeds, 'open=php-folder:plugins/Seeds/src');
  const plugin = 'php-file:plugins/Seeds/src/SeedsPlugin.php';
  await expect(box(page, plugin)).toContainText('has routes');
  await near(plugin);
});

// The note above the picture gets a second line with this click, so the
// stage gets lower: the box must still be left of the card (12b).
test('a chosen box is left of the card also when the note gets a second line', async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 800 });
  const table = 'view=impact&open=php-folder:src/Model/Table&sel=php-file:src/';
  await open(page, pages().library, `${table}Controller/BooksController.php`);
  await page.click('#fit');
  const before = (await page.locator('#stage').boundingBox()).height;
  await goTo(page, `${table}Model/Table/AuthorsTable.php`);
  expect((await page.locator('#stage').boundingBox()).height).toBeLessThan(before);
  const own = await page.locator('#map .box.selected .shape').boundingBox();
  const card = await page.locator('.card').boundingBox();
  expect(own.x + own.width).toBeLessThanOrEqual(card.x);
});
