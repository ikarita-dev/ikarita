// The outside services, the databases and the jobs on the page (21d): the
// card has the facts, the section `Not known from the code` of its role,
// and the words of the relations `package`, `consumes` and `runs`; the
// automatic check passes on each picture with each box selected.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, snapshot, canonical, shownLevels, watch, open, goTo, selectBox } = require('../support/page');

const NOT_KNOWN = {
  outside: [
    'Whether a key of this service is set in production. The map reads the names of variables, never their values.',
    'Why the app needs this service, beyond what the descriptions of its users say.',
    'What the app does when this service fails or has no key, and which other service can do the same job.',
    'How important this service is for the people who use the app.',
  ],
  data: [
    'Where the data is kept in production, and whether these parts use one place or several.',
    'What data it keeps, beyond what the descriptions of its users say.',
    'What the app does when it is not available.',
    'How important it is for the people who use the app.',
  ],
  job: [
    'Whether this schedule runs in production. A deploy can change it.',
    'Why the app needs this job, beyond what the description of the part that it runs says.',
    'What happens when the job fails.',
    'How important it is for the people who use the app.',
  ],
};

const card = (page) => page.locator('.card');

// The headings of the card from top to bottom, as the reader sees them.
async function sectionTitles(page) {
  return card(page).locator('.card-heading').evaluateAll((all) => all
    .map((heading) => [heading.getBoundingClientRect().top, heading.firstChild.textContent])
    .sort((a, b) => a[0] - b[0]).map(([, text]) => text));
}

test('the card of a service has its facts, what the code does not prove, and the packages that use it', async ({ page }) => {
  const file = pages().services;
  const watched = await watch(page, file);
  await open(page, file, '');
  await selectBox(page, 'service:stripe');
  await expect(card(page).locator('.card-label')).toHaveText('Stripe');
  await expect(card(page).locator('.card-kind')).toContainText('payment service');
  await expect(card(page).locator('.card-kind .role-sign')).toHaveCount(1);
  await expect(card(page).locator('.about .fact').first()).toContainText('package ');
  await expect(card(page).locator('.not-known li')).toHaveText(NOT_KNOWN.outside);
  await expect(card(page).locator('.used-by')).toContainText('package stripe');
  expect(await sectionTitles(page)).toEqual(['Used for', 'Facts', 'Not known from the code', 'Uses', 'Used by', 'Code']);
  // The large card: Facts, then Not known from the code, then Code in the
  // first column; Uses and Used by in the second.
  await card(page).locator('.card-size:not(.card-fold)').click();
  const top = (cls) => card(page).locator(`.${cls} .card-heading`).evaluate((node) => node.getBoundingClientRect().top);
  expect(await top('about')).toBeLessThan(await top('not-known'));
  expect(await top('not-known')).toBeLessThan(await top('code'));
  await card(page).locator('.card-size:not(.card-fold)').click();
  await selectBox(page, 'database:postgresql');
  await expect(card(page).locator('.card-kind .role-sign')).toHaveCount(0);
  await expect(card(page).locator('.not-known li')).toHaveText(NOT_KNOWN.data);
  expect(await sectionTitles(page)).toEqual(['Used for', 'Facts', 'Not known from the code', 'Uses', 'Used by', 'Code']);
  // A code part has no such section.
  const data = snapshot(file);
  const home = data.levels.find((level) => level.open === data.homeOpen);
  const code = home.places.boxes.find((place) => place.band === 'code').part;
  await goTo(page, canonical({ open: data.homeOpen, sel: code }, data.homeOpen));
  await expect(card(page).locator('.not-known')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('the card of a job has its schedule, and the words of runs and of takes messages from', async ({ page }) => {
  const file = pages().jobs;
  const watched = await watch(page, file);
  await open(page, file, '');
  await selectBox(page, 'cron-trigger:nightly');
  await expect(card(page).locator('.about')).toContainText('schedule (UTC) 0 3 * * *');
  await expect(card(page).locator('.not-known li')).toHaveText(NOT_KNOWN.job);
  expect(await sectionTitles(page)).toEqual(['Facts', 'Not known from the code', 'Uses', 'Used by', 'Code']);
  await expect(card(page).locator('.uses')).toContainText('runs scheduled');
  await selectBox(page, 'queue-consumer:orders');
  await expect(card(page).locator('.uses')).toContainText('takes messages from orders');
  // The jobs are the first row of the frame, above the code that they run.
  const top = async (part) => (await page.locator(`#map .box[data-part="${part}"]`).boundingBox()).y;
  expect(await top('cron-trigger:nightly')).toBeLessThan(await top('crate:nightly'));
  expect(await watched.all()).toEqual([]);
});

for (const ground of ['ink', 'paper']) {
  test(`the automatic check on the services and the jobs on ${ground}`, async ({ page }) => {
    const problems = [];
    for (const file of [pages().services, pages().jobs]) {
      const data = snapshot(file);
      await open(page, file, '');
      if (ground === 'paper') await page.click('#ground [data-ground="paper"]');
      for (const { open: level, places } of shownLevels(data)) {
        for (const sel of [null, ...places.boxes.map((place) => place.part)]) {
          const text = canonical({ open: level, sel }, data.homeOpen);
          await goTo(page, text);
          for (const problem of await page.evaluate(inPage)) problems.push(`[${text}] ${problem}`);
        }
      }
    }
    expect(problems).toEqual([]);
  });
}

// The chip `outside` never cuts the kind word of an outside box (D435): in
// each picture of a part with parts inside, the word, the label and the
// chip of each outside box show in full.
test('the kind word of an outside box is never cut', async ({ page }) => {
  const file = pages().services;
  const parents = new Set(snapshot(file).now.parts.map((part) => part.parent).filter(Boolean));
  let seen = 0;
  for (const name of parents) {
    await open(page, file, `open=${encodeURIComponent(name)}`);
    const cut = await page.locator('#map .box.outside').evaluateAll((boxes) => boxes
      .flatMap((box) => [box.querySelector('.l1'), box.querySelector('.l2'), box.querySelector('.l2 .label')])
      .filter((line) => line.scrollWidth > line.clientWidth + 0.5)
      .map((line) => line.textContent));
    seen += await page.locator('#map .box.outside').count();
    expect(cut, `cut words in the picture of ${name}`).toEqual([]);
  }
  expect(seen).toBeGreaterThan(0);
});

// The box of a service shows its one package whole: the full name, never
// cut in the middle, and the manifest only when it fits (D442). For a
// service of a Rails app, the gem comes before the npm package (D443).
test('the package line of a service box is never cut, and a Rails app shows its gem first', async ({ page }) => {
  const file = pages().railsServices;
  await open(page, file, 'open=');
  const summary = (name) => page.locator(`#map .box[data-part="${name}"] .summary`);
  await expect(summary('service:anthropic').locator('code')).toHaveText('@ai-sdk/anthropic');
  await expect(summary('service:twilio').locator('code')).toHaveText('twilio-ruby');
  const facts = '#map .box.outside-service .summary, #map .box.store .summary';
  await expect(page.locator(facts)).toHaveCount(2);
  const cut = await page.locator(facts).evaluateAll((all) => all
    .filter((line) => line.scrollHeight > line.clientHeight + 0.5 || line.scrollWidth > line.clientWidth + 0.5)
    .map((line) => line.textContent));
  expect(cut).toEqual([]);
  // A package name breaks on no hyphen: the name is on one line.
  const broken = await page.locator('#map .box.outside-service .summary code').evaluateAll((all) => all
    .filter((code) => code.getClientRects().length > 1)
    .map((code) => code.textContent));
  expect(broken).toEqual([]);
  // The card keeps each package with its manifest.
  await selectBox(page, 'service:twilio');
  await expect(page.locator('.card .about .fact')).toHaveText([/^package @twilio\/voice-sdk .* in package\.json$/, /^package twilio-ruby .* in Gemfile$/]);
});
