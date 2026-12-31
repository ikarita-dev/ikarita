// The picture of an open folder (33i) in a Laravel app: the controllers, the
// components of Livewire that a page shows, and the three views.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, watch, open, shown } = require('../support/page');

const CONTROLLERS = 'php-folder:app/Http/Controllers';
const SHOWS = 'php-file:app/Http/Controllers/ShowController.php';
const LIVEWIRE = 'php-folder:app/Http/Livewire';
const DATABASE = 'database:mysql';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

for (const view of ['structure', 'change', 'impact']) {
  test(`the folder of the controllers opens from left to right in ${view}`, async ({ page }) => {
    const watched = await watch(page, pages().theatre);
    await open(page, pages().theatre, `view=${view}&open=${CONTROLLERS}`);
    await expect(box(page, 'route-file:routes')).toContainText('11 URLs');
    await expect(box(page, SHOWS)).toContainText('/ +6');
    await expect(box(page, 'php-folder:app/Models')).toContainText('3 of 9 used here');
    const x = (part) => box(page, part).evaluate((node) => node.getBoundingClientRect().x);
    const all = [await x('route-file:routes'), await x(SHOWS), await x('php-folder:app/Models')];
    expect(all).toEqual([...all].sort((a, b) => a - b));
    expect(await page.evaluate(inPage)).toEqual([]);
    expect(await watched.all()).toEqual([]);
  });
}

test('an address of a controller shows its way, and the database its tables', async ({ page }) => {
  await open(page, pages().theatre, `open=${CONTROLLERS}&sel=${SHOWS}`);
  await page.locator('.card').getByRole('button', { name: 'Follow GET /report/seats' }).click();
  await expect(page.locator('#map')).toHaveClass(/follows/);
  expect(await shown(page)).toMatchObject({ open: CONTROLLERS, sel: null });
  await expect(box(page, SHOWS)).toHaveClass(/on-way/);
  await expect(box(page, DATABASE)).toHaveClass(/on-way/);
  await open(page, pages().theatre, `open=${CONTROLLERS}&sel=${DATABASE}`);
  await expect(page.locator('.card .tables .count-chip')).toHaveText('10');
});

test('a page shows the components of Livewire, in the first picture and in their folder', async ({ page }) => {
  const said = page.locator('#map').getByText('shows', { exact: true });
  await open(page, pages().harbour, '');
  await expect(box(page, LIVEWIRE)).toContainText('3 files for 3 URLs');
  // The routes show the page, the page shows the components, and they show theirs.
  await expect(said).toHaveCount(3);
  await open(page, pages().harbour, `open=${LIVEWIRE}`);
  await expect(box(page, 'php-file:app/Http/Livewire/Boats/Departures.php')).toContainText('reads and writes boats');
  await expect(said.first()).toBeVisible();
  expect(await page.evaluate(inPage)).toEqual([]);
});
