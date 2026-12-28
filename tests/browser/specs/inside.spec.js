// The picture of an open folder (33i): the complete list of the tables on the
// card, and the way of an address on the open picture.

const { test, expect } = require('../support/test');
const { afterFit } = require('../support/checks');
const { pages, watch, open, goTo, shown, encode } = require('../support/page');

const DATABASE = 'database:postgresql';
const REPAIRS = 'js-folder:app/repairs';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const lit = (page) => page.locator('#map .box.on-way:not(.open-folder)').evaluateAll((all) => all.map((own) => own.dataset.part).sort());

test('the card of the database has each table that the folder asks, with the file outside that asks it', async ({ page }) => {
  const watched = await watch(page, pages().cycles);
  await open(page, pages().cycles, `open=js-folder:lib&sel=${DATABASE}`);
  await expect(box(page, DATABASE)).toContainText('5 of 6 tables');
  await expect(box(page, DATABASE)).not.toContainText('through');
  const list = page.locator('.card .tables');
  await expect(list.locator('.count-chip')).toHaveText('5');
  expect(await list.locator('.fact').allTextContents()).toEqual([
    'bikes · read · through db/customers.ts', 'customers · read · through db/customers.ts', 'mechanics · read',
    'repairs · read · through db/repairs.ts', 'sessions · written',
  ]);
  // The first picture has no such list: its words are for the App.
  await goTo(page, `sel=${DATABASE}`);
  await expect(page.locator('.card .used-for')).toHaveCount(1);
  await expect(list).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('Follow stays on the open folder when the picture has each step', async ({ page }) => {
  await open(page, pages().cycles, `open=${REPAIRS}&sel=js-file:app/repairs/new/page.tsx`);
  await page.locator('.card').getByRole('button', { name: 'Follow /repairs/new' }).click();
  await expect(page.locator('#map')).toHaveClass(/follows/);
  const folder = { open: REPAIRS, sel: null };
  expect(await shown(page)).toMatchObject(folder);
  const way = ['database:postgresql', 'js-file:app/repairs/new/actions.ts', 'js-file:app/repairs/new/page.tsx', 'js-file:db/bikes.ts', 'js-file:db/repairs.ts'];
  expect(await lit(page)).toEqual(way);
  // Each file says only its own tables.
  await expect(box(page, 'js-file:db/repairs.ts').locator('.item-text')).toHaveText('writes repairs');
  await expect(box(page, 'js-file:db/bikes.ts').locator('.item-text')).toHaveText('reads bikes');
  expect(await page.evaluate(afterFit)).toEqual([]);
  await page.reload();
  await expect(page.locator('#map')).toHaveClass(/follows/);
  expect(await shown(page)).toMatchObject(folder);
  expect(await lit(page)).toEqual(way);
});

test('Follow goes to the first picture when a step is not in the open one', async ({ page }) => {
  await open(page, pages().cycles, `open=${REPAIRS}&follow=${encode('/repairs/[id]')}`);
  await expect(page.locator('#map')).toHaveClass(/follows/);
  // The e-mail asks a file that this folder does not use itself.
  expect((await shown(page)).open).toBe('js-app:.');
});

test('the file that opens the database has no box, and the cards and Impact have it', async ({ page }) => {
  const [folder, actions, client] = ['js-folder:app/notes', 'js-file:app/notes/actions.ts', 'js-file:db/client.ts'];
  const names = (cls) => page.locator(`.card .${cls} .neighbour-part`).allTextContents();
  await open(page, pages().notes, `open=${folder}&sel=${actions}`);
  await expect(box(page, actions)).toBeVisible();
  await expect(box(page, client)).toHaveCount(0);
  expect(await names('uses')).toEqual(['PostgreSQL database PostgreSQL', 'TypeScript file client.ts', 'TypeScript file schema.ts']);
  expect(await names('used-by')).toEqual(['TypeScript file page.tsx']);
  await goTo(page, `view=impact&open=${folder}&sel=${actions}`);
  await expect(page.locator('#note .impact-line')).toContainText('1 part that uses it may break. ▼ It uses 3 parts.');
  // The folder, in the picture above it.
  await goTo(page, `open=js-folder:app&sel=${folder}`);
  expect(await names('uses')).toContain('TypeScript file client.ts');
  // The other side: who uses the file.
  await goTo(page, `open=js-folder:db&sel=${client}`);
  expect(await names('used-by')).toContain('TypeScript file actions.ts');
});

test('a click on the last row shows each file of the folder in columns, and a hidden file can be selected', async ({ page }) => {
  const watched = await watch(page, pages().notes);
  for (const [name, count, zoom] of [['many', 81, 50], ['most', 300, 30]]) {
    const folder = `js-folder:lib/${name}`;
    const rows = page.locator(`#map .box[data-part^="js-file:lib/${name}/"]`);
    const places = () => rows.evaluateAll((all) => all.map((row) => [row.dataset.part, row.getAttribute('transform')]));
    await open(page, pages().notes, `open=${folder}`);
    await expect(rows).toHaveCount(12);
    const before = await places();
    await page.locator('#map .more-row', { hasText: `+${count - 12} more` }).click();
    await expect(rows).toHaveCount(count);
    await expect(page.locator('#map .more-row')).toHaveCount(0);
    // The rows of the short picture stay where they are.
    const after = await places();
    expect(after).toEqual(expect.arrayContaining(before));
    expect(new Set(after.map(([, place]) => place.split(' ')[0])).size).toBeGreaterThan(1);
    // The words can be read.
    expect(Number.parseInt(await page.locator('#percent').innerText(), 10), folder).toBeGreaterThanOrEqual(zoom);
    // The rows do not need the click when the position names one of them.
    const last = `part-${count + 99}.ts`;
    for (const view of ['structure', 'change', 'impact']) {
      await open(page, pages().notes, `view=${view}&open=${folder}&sel=js-file:lib/${name}/${last}`);
      await expect(rows).toHaveCount(count);
      await expect(page.locator('.card')).toContainText(last);
    }
  }
  expect(await watched.all()).toEqual([]);
});
