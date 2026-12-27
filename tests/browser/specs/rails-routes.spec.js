// The routes, the views and the associations of a Rails app on the card
// (27e, release B): a controller card lists its routes and its views, a
// route label breaks only after a `/`, and an association line says its
// call, not `constant` (D444).

const fs = require('node:fs');
const { test, expect } = require('../support/test');
const { pages, open, snapshot } = require('../support/page');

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
  // A long route breaks after a `/`, never inside a name: a break
  // between two pieces.
  await expect(labels.nth(3).locator('wbr')).toHaveCount(3);
  const place = page.locator('.card .entry-place .place').nth(3);
  await expect(place).toHaveText('app/controllers/patients_controller.rb:15');
  await expect(place.locator('wbr')).toHaveCount(2);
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
test('a long box label breaks only at a natural point', async ({ page }, info) => {
  // Large boxes with long names: the crates of a repository.
  const names = ['appointments_controller.rb', 'fleet-webhooks/version-2', 'reminders-by-e-mail-job'];
  const text = fs.readFileSync(pages().fleet, 'utf8');
  const { now, folders } = snapshot(pages().fleet);
  const labels = now.parts.filter((part) => part.role === 'app').map((part) => part.label);
  const file = info.outputPath('long.html');
  fs.writeFileSync(file, labels.reduce((all, label, at) => all.replaceAll(`"label":"${label}"`, `"label":"${names[at % names.length]}"`), text));
  let checked = 0;
  for (const hash of ['open=', ...folders.map(({ name }) => `open=${name}`)]) {
    await open(page, file, hash);
    const lines = await page.locator('#map .label.wraps').evaluateAll((all) => all.map((label) => ({
      label: label.textContent,
      lines: [...label.children].map((line) => ({
        text: line.textContent,
        rows: line.getClientRects().length,
        cut: line.scrollWidth > line.clientWidth + 0.5,
      })),
    })));
    checked += lines.length;
    for (const { label, lines: [one, two] } of lines) {
      expect(one.text + two.text).toBe(label);
      expect(one.text.endsWith('_') || one.text.endsWith('-') || one.text.endsWith('/') || one.text.endsWith(' ') || /^\.[^.]*$/.test(two.text)).toBe(true);
      expect([one.rows, two.rows, one.cut, two.cut]).toEqual([1, 1, false, false]);
    }
  }
  expect(checked).toBeGreaterThan(0);
});

// The buttons at the corner cover no text of a scrolled card (31f): the text
// goes under the ground at the top of the card.
test('the buttons of the size and of the fold stand on a ground of their own in a scrolled card', async ({ page }) => {
  await open(page, pages().railsRoutes, 'open=ruby-folder:app/controllers&sel=ruby-file:app/controllers/appointments_controller.rb');
  const card = page.locator('.card');
  // The text that shows at a place of a button, or nothing.
  const covered = () => card.evaluate((node) => {
    const found = [];
    for (const button of [...node.querySelectorAll('.card-size')].filter((own) => own.getClientRects().length > 0)) {
      const { left, right, top, bottom } = button.getBoundingClientRect();
      button.style.visibility = 'hidden';
      for (const x of [left + 2, (left + right) / 2, right - 2]) {
        for (const y of [top + 2, (top + bottom) / 2, bottom - 2]) {
          const seen = document.elementFromPoint(x, y);
          if (!seen.matches('.card, .card-body, .card-content, .card-head')) found.push(seen.className || seen.tagName);
        }
      }
      button.style.visibility = '';
    }
    return found;
  });
  for (const large of [false, true]) {
    if (large) {
      await page.setViewportSize({ width: 1440, height: 420 });
      await card.locator('.card-size:not(.card-fold)').click();
    }
    // The head stays readable: its name is above the ground.
    await card.locator('.card-body').evaluate((body) => { body.scrollTop = 0; });
    expect(await card.locator('.card-label').evaluate((label) => {
      const box = label.getBoundingClientRect();
      return document.elementFromPoint(box.left + 4, box.top + box.height / 2) === label;
    })).toBe(true);
    const most = await card.locator('.card-body').evaluate((body) => body.scrollHeight - body.clientHeight);
    expect(most).toBeGreaterThan(60);
    for (let top = 0; top <= Math.min(most, 600); top += 7) {
      await card.locator('.card-body').evaluate((body, to) => { body.scrollTop = to; }, top);
      expect(await covered(), `${large ? 'large' : 'small'}, scrolled ${top}`).toEqual([]);
    }
  }
});
