// The five roles on the page (12b, "The shape of each role"; D204, D216):
// the page draws the parts of a language that it does not know, with the
// word of the reader, a shape for each role, and a sign for an outside
// service and for a job.

const { test, expect } = require('@playwright/test');
const { inPage, afterFit } = require('../support/checks');
const { pages, snapshot, canonical, watch, open, goTo, selectBox } = require('../support/page');

const APP = 'ruby-app:shop';
const SERVICE = 'gem-service:stripe';
const JOB = 'ruby-cron:shop/nightly';
const DATA = 'postgres:shop';
const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);

test('each role has its shape, its word and a sign that is not a colour', async ({ page }) => {
  const file = pages().later;
  const watched = await watch(page, file);
  // Home is inside the one app (D109), so the test goes to level 1.
  await open(page, file, 'open=');
  for (const [part, word, sign] of [[APP, 'Rails app', null], [DATA, 'PostgreSQL database', null], [SERVICE, 'payment API', 'outside service'], [JOB, 'scheduled task', 'job']]) {
    await expect(box(page, part).locator('.kind')).toHaveText(word);
    await expect(box(page, part).locator('.role-sign')).toHaveCount(sign ? 1 : 0);
    const label = part === DATA ? 'shop_production' : part.split(/[:/]/).pop();
    await expect(box(page, part)).toHaveAttribute('aria-label', new RegExp(`^${word} ${label}${sign ? `, ${sign}` : ''}$`));
  }
  // The shapes, with each number removed, are all different.
  const shapes = await page.locator('#map .box .shape').evaluateAll((all) => all.map((shape) => shape.getAttribute('d').replace(/[\d.-]+/g, '')));
  expect(new Set(shapes).size).toBe(4);
  // The list has a row for a part of each of the five roles.
  const icons = await page.locator('.tree .row .icon').evaluateAll((all) => all.map((icon) => icon.innerHTML));
  expect(new Set(icons).size).toBe(5);
  expect(await watched.all()).toEqual([]);
});

test('the legend explains the two signs only on a map that has them', async ({ page }) => {
  await open(page, pages().later, '');
  await page.click('#facts .legend-button');
  await expect(page.locator('#legend')).toContainText('An outside service: a service of another owner that the code calls.');
  await expect(page.locator('#legend')).toContainText('A job: code that runs on a time or on a message, not on a request.');
  await expect(page.locator('#legend .role-sign')).toHaveCount(2);
  await open(page, pages().shop, '');
  await page.click('#facts .legend-button');
  await expect(page.locator('#legend .role-sign')).toHaveCount(0);
  await expect(page.locator('#legend')).not.toContainText('outside service');
});

test('the card of an outside service has its sign, and says that it has no fact', async ({ page }) => {
  await open(page, pages().later, '');
  await selectBox(page, SERVICE);
  const card = page.locator('.card');
  await expect(card.locator('.card-kind .role-sign')).toHaveCount(1);
  await expect(card.locator('.about')).toContainText('None.');
  await selectBox(page, JOB);
  await expect(card.locator('.about')).toContainText('defined in shop/config/recurring.yml');
});

for (const ground of ['ink', 'paper']) {
  test(`the automatic check on the five roles on ${ground}`, async ({ page }) => {
    const file = pages().later;
    const data = snapshot(file);
    const watched = await watch(page, file);
    await open(page, file, '');
    if (ground === 'paper') await page.click('#ground [data-ground="paper"]');
    const problems = [];
    for (const { open: level, places } of data.levels) {
      for (const view of ['structure', 'change', 'impact']) {
        for (const sel of [null, ...places.boxes.map((place) => place.part)]) {
          const text = canonical({ view, open: level, sel }, data.homeOpen);
          await goTo(page, text);
          for (const problem of await page.evaluate(inPage)) problems.push(`[${text}] ${problem}`);
          if (sel === null) continue;
          await page.click('#fit');
          await page.evaluate(() => new Promise((resolve) => { requestAnimationFrame(() => resolve()); }));
          for (const problem of await page.evaluate(afterFit)) problems.push(`[${text}] fit ${problem}`);
        }
      }
    }
    // On an outside box the chip shows whole, also after a long word; a job
    // has none (D890).
    await goTo(page, canonical({ open: 'ruby-folder:shop/app/models' }, data.homeOpen));
    const cut = await page.locator('#map .box.outside').evaluateAll((all) => all.filter((item) => {
      const chip = item.querySelector('.outside-word');
      if (item.classList.contains('job')) return chip !== null;
      return chip.getBoundingClientRect().right > item.querySelector('.l2').getBoundingClientRect().right + 0.5;
    }).length);
    expect(cut).toBe(0);
    problems.push(...await watched.all());
    expect(problems.slice(0, 40), `${problems.length} problems`).toEqual([]);
  });
}
