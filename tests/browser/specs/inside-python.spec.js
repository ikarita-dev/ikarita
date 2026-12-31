// The picture of an open folder (33i) in a Python app: the file of the routes,
// the views, the schedules that start work, and the three views.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, watch, open, shown } = require('../support/page');

const CLINIC = 'python-folder:clinic';
const BILLS = 'python-folder:clinic/bills';
const VIEWS = 'python-file:clinic/bills/views.py';
const ROUTES = 'python-file:clinic/urls.py';
const DATABASE = 'database:postgresql';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const job = (page, name) => box(page, `celery-beat:${name}`);

for (const view of ['structure', 'change', 'impact']) {
  test(`the folder of a Django app opens from left to right in ${view}`, async ({ page }) => {
    const watched = await watch(page, pages().doctors);
    await open(page, pages().doctors, `view=${view}&open=${BILLS}`);
    await expect(box(page, ROUTES)).toContainText('7 URLs in 2 files');
    await expect(box(page, VIEWS)).toContainText('/bills/all/ +2');
    await expect(job(page, 'check-payments')).toContainText('Celery schedule');
    const x = (part) => box(page, part).evaluate((node) => node.getBoundingClientRect().x);
    const all = [await x(ROUTES), await x(VIEWS), await x('python-folder:clinic/visits')];
    expect(all).toEqual([...all].sort((a, b) => a - b));
    expect(await x('celery-beat:check-payments')).toBeLessThan(all[1]);
    expect(await page.evaluate(inPage)).toEqual([]);
    expect(await watched.all()).toEqual([]);
  });
}

test('an address of a view shows its way to the table that it writes', async ({ page }) => {
  await open(page, pages().doctors, `open=${BILLS}&sel=${VIEWS}`);
  await page.locator('.card').getByRole('button', { name: 'Follow POST /bills/<int:pk>/pay/' }).click();
  await expect(page.locator('#map')).toHaveClass(/follows/);
  expect(await shown(page)).toMatchObject({ open: BILLS, sel: null });
  await expect(box(page, VIEWS)).toHaveClass(/on-way/);
  await expect(box(page, DATABASE)).toHaveClass(/on-way/);
  await expect(box(page, DATABASE)).toContainText('writes bills_bill');
});

test('many schedules are one frame, and `+N more` shows each of them', async ({ page }) => {
  const watched = await watch(page, pages().doctors);
  await open(page, pages().doctors, `open=${CLINIC}`);
  await expect(page.getByText('Celery schedules · 7 start work here')).toBeVisible();
  await expect(page.locator('#map .line-word', { hasText: /^starts$/ })).toHaveCount(1);
  await expect(page.locator('#map .box[data-part^="celery-beat:"]')).toHaveCount(5);
  await page.getByRole('button', { name: '+2 more' }).click();
  await expect(page.locator('#map .box[data-part^="celery-beat:"]')).toHaveCount(7);
  await job(page, 'send-open-bills').click();
  await expect(page.locator('.card')).toContainText('send-open-bills');
  await expect(page.locator('.card')).not.toContainText('schedules outside');
  expect(await page.evaluate(inPage)).toEqual([]);
  expect(await watched.all()).toEqual([]);
});
