// The open folder of the helpers in a Next.js app (33g, D977): the way from
// the sign-in to the e-mail, with no click.

const { test, expect } = require('@playwright/test');
const { pages, snapshot, watch, open } = require('../support/page');

const LIB = 'js-folder:lib';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const place = (page, part) => box(page, part).evaluate((own) => own.getBoundingClientRect().toJSON());
// The rows of the frame, from the top: the name and the words.
const rows = (page) => page.locator('#map .box[data-part^="js-file:lib/"]').evaluateAll((all) => all
  .map((own) => [own.getBoundingClientRect().y, own.querySelector('.name, .label')?.textContent, own.querySelector('.item-text')?.textContent])
  .sort((a, b) => a[0] - b[0]).map((own) => own.slice(1)));

test('the first picture has the way from the sign-in to the e-mail', async ({ page }) => {
  const watched = await watch(page, pages().login);
  await open(page, pages().login);
  expect(await rows(page)).toEqual([
    ['login.ts', 'signs in'],
    ['letters.ts', '2 e-mail functions'],
    ['post.ts', 'sends e-mails'],
    ['mail.ts', 'sends e-mails'],
    ['payments.ts', 'takes payments'],
    ['session.ts', expect.stringMatching(/^asks (the database|\w+ \+1|2 tables)$/)],
  ]);
  await expect(page.locator('#map .more-row', { hasText: '+10 more' })).toHaveCount(1);
  expect(await watched.all()).toEqual([]);
});

test('no word of a row is cut, and no row covers another box', async ({ page }) => {
  await open(page, pages().login);
  const cut = await page.locator('#map .item-text').evaluateAll((all) => all.filter((own) => own.scrollWidth > own.clientWidth + 1).map((own) => own.textContent));
  expect(cut).toEqual([]);
  const all = await page.locator('#map .box[data-part^="js-file:lib/"]').evaluateAll((own) => own.map((one) => one.getBoundingClientRect().toJSON()).sort((a, b) => a.y - b.y));
  for (const [at, one] of all.entries()) if (at > 0) expect(one.y).toBeGreaterThanOrEqual(all[at - 1].bottom - 0.5);
  const frame = await place(page, LIB);
  for (const one of all) {
    expect(one.left).toBeGreaterThanOrEqual(frame.left);
    expect(one.right).toBeLessThanOrEqual(frame.right);
  }
});

test('the services of the rows are below the folder', async ({ page }) => {
  await open(page, pages().login);
  const frame = await place(page, LIB);
  for (const service of ['service:smtp', 'service:stripe']) {
    const own = await place(page, service);
    expect(own.top).toBeGreaterThan(frame.bottom);
    expect(own.left).toBeGreaterThanOrEqual(frame.left - 1);
  }
});

test('a click on a row shows its card, and `+N more` opens the folder', async ({ page }) => {
  const watched = await watch(page, pages().login);
  await open(page, pages().login);
  await box(page, 'js-file:lib/letters.ts').click();
  await expect(page.locator('.card')).toContainText('letters.ts');
  await page.keyboard.press('Escape');
  await page.locator('#map .more-row', { hasText: '+10 more' }).click();
  await expect(box(page, 'js-folder:lib/notes')).toHaveCount(1);
  expect(await watched.all()).toEqual([]);
});

test('the view Change marks a changed row and says that a hidden file changed', async ({ page }) => {
  await open(page, pages().login);
  await page.locator('#views [data-view="change"]').click();
  await expect(box(page, 'js-file:lib/login.ts')).toBeVisible();
  await expect(page.locator('#map .more-row', { hasText: '+10 more, 1 changed' })).toHaveCount(1);
});

// What is inside the selected folder belongs to it: it is not dim, and it
// has no mark of "uses" or "used by" (12c). One rule for each framework.
for (const name of ['login', 'theatre', 'workshop', 'bikes', 'desk', 'stock']) {
  test(`the boxes in a selected open folder have their normal look: ${name}`, async ({ page }) => {
    const file = pages()[name];
    const parents = new Map(snapshot(file).now.parts.map((part) => [part.name, part.parent]));
    const isInside = (part, folder) => {
      for (let up = parents.get(part); up; up = parents.get(up)) if (up === folder) return true;
      return false;
    };
    await open(page, file);
    const folders = await page.locator('#map .open-folder').evaluateAll((all) => all.map((own) => own.dataset.part));
    let found = 0;
    for (const folder of folders) {
      for (const view of ['structure', 'impact']) {
        await page.evaluate((hash) => { window.location.hash = hash; }, `view=${view}&sel=${encodeURIComponent(folder)}`);
        await expect(box(page, folder).first()).toHaveClass(/selected/);
        const boxes = await page.locator('#map .box[data-part]').evaluateAll((all) => all.map((own) => [own.dataset.part, own.matches('.dim, .marked')]));
        const inside = boxes.filter(([part]) => isInside(part, folder));
        found += inside.length;
        expect(inside.filter(([, isMarked]) => isMarked)).toEqual([]);
      }
    }
    expect(found).toBeGreaterThan(0);
  });
}

test('the view Change draws one line for one new relation', async ({ page }) => {
  await open(page, pages().payments);
  await page.locator('#views [data-view="change"]').click();
  const line = (from, to) => page.locator(`#map .line[data-from="${from}"][data-to="${to}"]`);
  await expect(line('js-folder:app/api', 'js-file:lib/payments.ts')).toBeVisible();
  await expect(line('js-folder:app/api', LIB)).toBeHidden();
  await expect(line(LIB, 'service:stripe')).toBeHidden();
  await expect(line('js-file:lib/payments.ts', 'service:stripe')).toBeVisible();
  // The selected folder shows its own lines.
  await box(page, LIB).click({ position: { x: 60, y: 12 } });
  await expect(line(LIB, 'service:stripe')).toBeVisible();
});
