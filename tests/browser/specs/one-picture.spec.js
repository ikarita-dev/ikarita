// One picture for the repository and its App in the root folder (07b, 12d,
// 12f, D1085): a Next.js app with a Worker and two packages.

const { test, expect } = require('../support/test');
const { ScratchRepo } = require('../support/repo');
const { inPage, afterFit } = require('../support/checks');
const { watch, open, goTo, shown } = require('../support/page');

const APP = 'js-app:.';
const WORKER = 'js-app:workers/reminders';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
let file;

test.beforeAll(({}, info) => {
  const repo = ScratchRepo.ofExample(info.project.outputDir, `one-picture-${info.project.name}-${process.pid}`, 'js-next-and-worker');
  file = `${repo.folder}/one-picture.html`;
  repo.run(['open', '--out', file]);
});

test('the picture of the App has the other Apps of the repository, with their data and their jobs', async ({ page }) => {
  const watched = await watch(page, file);
  await open(page, file, '');
  await expect(box(page, WORKER).locator('.kind')).toHaveText('Worker');
  await expect(box(page, WORKER).locator('.inside')).toContainText('inside');
  for (const part of ['js-app:packages/money', 'js-app:packages/mail', 'cron-trigger:reminders', 'service:resend', 'js-folder:app']) {
    await expect(box(page, part)).toHaveCount(1);
  }
  await expect(page.locator(`#map .line:not(.quiet-line)[data-from="cron-trigger:reminders"][data-to="${WORKER}"]`)).toHaveCount(1);
  await expect(page.locator('#path .crumb')).toHaveCount(1);
  await expect(page.locator('#path .crumb-kind')).toHaveCount(0);
  for (const sel of ['', WORKER, APP]) {
    await goTo(page, sel && `sel=${sel}`);
    expect(await page.evaluate(inPage)).toEqual([]);
    if (sel) expect(await page.evaluate(afterFit)).toEqual([]);
  }
  expect(await watched.all()).toEqual([]);
});

test('the first row of the tree, the first step of the path, Escape and an old link show the picture of the App', async ({ page }) => {
  const home = { open: APP, sel: null, hash: '' };
  await open(page, file, '');
  await page.locator('#aside .row').first().click();
  expect(await shown(page)).toMatchObject(home);
  await box(page, WORKER).locator('.inside').click();
  expect((await shown(page)).open).toContain('workers/reminders');
  await page.locator('#path .crumb').first().click();
  expect(await shown(page)).toMatchObject(home);
  await box(page, WORKER).locator('.inside').click();
  for (let at = 0; at < 3 && (await shown(page)).open !== APP; at += 1) await page.keyboard.press('Escape');
  expect(await shown(page)).toMatchObject({ open: APP });
  await open(page, file, 'open=');
  expect(await shown(page)).toMatchObject(home);
  await open(page, file, `view=impact&open=&sel=${WORKER}`);
  expect(await shown(page)).toMatchObject({ view: 'impact', open: APP, sel: WORKER });
  await expect(box(page, WORKER)).toHaveClass(/selected/);
});
