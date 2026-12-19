// The routes, the views and the associations of a Rails app on the card
// (27e, release B): a controller card lists its routes and its views, a
// route label breaks only after a `/`, and an association line says its
// call, not `constant` (D444).

const { test, expect } = require('@playwright/test');
const { pages, open } = require('../support/page');

const MODELS = 'open=ruby-folder:app/models';

test('a controller card lists its routes and its views', async ({ page }) => {
  const file = pages().railsRoutes;
  await open(page, file, 'open=ruby-folder:app/controllers&sel=ruby-file:app/controllers/patients_controller.rb');
  const labels = page.locator('.card .entry-label');
  await expect(labels).toHaveText([
    'DELETE /patients/:id', 'GET /patients', 'GET /patients/:id', 'GET /patients/:id/edit',
    'GET /patients/new', 'PATCH /patients/:id', 'POST /patients', 'PUT /patients/:id',
    'patients/edit.html.erb', 'patients/index.html.erb', 'patients/show.html.erb',
  ]);
  // A long route breaks after a `/`, never inside a name: a break after
  // each piece.
  await expect(labels.nth(3).locator('wbr')).toHaveCount(4);
  const place = page.locator('.card .entry-place .place').nth(3);
  await expect(place).toHaveText('app/controllers/patients_controller.rb:15');
  await expect(place.locator('wbr')).toHaveCount(3);
});

test('an association line says its call on one line', async ({ page }) => {
  const file = pages().railsRoutes;
  await open(page, file, `${MODELS}&sel=ruby-file:app/models/patient.rb`);
  const how = page.locator('.card .uses .how');
  await expect(how).toHaveText(['approximate: has_many :appointments', 'approximate: has_many :notes']);
  await page.setViewportSize({ width: 900, height: 700 });
  const broken = await page.locator('.card .uses .how code').evaluateAll((all) => all
    .filter((code) => code.getClientRects().length > 1)
    .map((code) => code.textContent));
  expect(broken).toEqual([]);
});

// A box label of two lines breaks only after `_`, `-`, `/` or a space, or
// before the last `.`; each line is whole, or ends with `…` (D450).
test('a long box label breaks only at a natural point', async ({ page }) => {
  const file = pages().railsRoutes;
  for (const hash of ['open=ruby-folder:app/controllers', MODELS]) {
    await open(page, file, hash);
    const lines = await page.locator('#map .label.wraps').evaluateAll((all) => all.map((label) => ({
      label: label.textContent,
      lines: [...label.children].map((line) => ({
        text: line.textContent,
        rows: line.getClientRects().length,
        cut: line.scrollWidth > line.clientWidth + 0.5,
      })),
    })));
    expect(lines.length).toBeGreaterThan(0);
    for (const { label, lines: [one, two] } of lines) {
      expect(one.text + two.text).toBe(label);
      expect(one.text.endsWith('_') || one.text.endsWith('-') || one.text.endsWith('/') || one.text.endsWith(' ') || /^\.[^.]*$/.test(two.text)).toBe(true);
      expect([one.rows, two.rows, one.cut, two.cut]).toEqual([1, 1, false, false]);
    }
  }
});
