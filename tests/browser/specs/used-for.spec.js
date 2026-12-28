// The card of 0.1.0-alpha.8 (22d): the section `Used for` of a service, a
// web address and a database, with its groups and its fold (D322, D325);
// only the variables of the service (D323); the line of the host in `Not
// known from the code` (D308); the words `address` and `calls`; the first
// 30 items of `Entry points and pages` (D314); the zoom when the card opens
// (D326, D331); and the grammar of the line of facts.

const { test, expect } = require('../support/test');
const { inPage } = require('../support/checks');
const { pages, snapshot, complete, canonical, shownLevels, watch, open, goTo, selectBox } = require('../support/page');
const { NEXT_PAGES } = require('../support/addresses');

const card = (page) => page.locator('.card');
const usedFor = (page) => card(page).locator('.used-for');

// The headings of the card from top to bottom, as the reader sees them.
async function sectionTitles(page) {
  return card(page).locator('.card-heading').evaluateAll((all) => all
    .map((heading) => [heading.getBoundingClientRect().top, heading.firstChild.textContent])
    .sort((a, b) => a[0] - b[0]).map(([, text]) => text));
}

test('Used for lists the innermost users by the path of their parent, with their description and how the code reaches the service', async ({ page }) => {
  const file = pages().services;
  const watched = await watch(page, file);
  await open(page, file, '');
  await selectBox(page, 'service:stripe');
  expect(await sectionTitles(page)).toEqual(['Used for', 'Facts', 'Not known from the code', 'Uses', 'Used by', 'Code']);
  await expect(usedFor(page).locator('.count-chip')).toHaveText('3');
  await expect(usedFor(page).locator('.used-path')).toHaveText(['api ›', 'web › src ›']);
  // The App `web` declares the package, and its files use it: the files
  // are the rows, not the App.
  await expect(usedFor(page).locator('.used-part')).toHaveText([/billing$/, /main\.ts$/, /pay\.ts$/]);
  await expect(usedFor(page).locator('.used-row .doc').first()).toHaveText('The bills of the orders.');
  await expect(usedFor(page).locator('.used-row .how').first()).toHaveText('package async-stripe');
  // A link of a row selects the part.
  await usedFor(page).locator('.used-part').first().click();
  await expect(card(page).locator('.card-label')).toHaveText(/billing$/);
  // A database has the section; a code part has none.
  await selectBox(page, 'database:postgresql');
  expect((await sectionTitles(page))[0]).toBe('Used for');
  const data = complete(file);
  const home = data.levels.find((level) => level.open === data.homeOpen);
  const code = home.boxes.find((place) => place.band === 'code').part;
  await goTo(page, canonical({ open: data.homeOpen, sel: code }, data.homeOpen));
  await expect(card(page).locator('.used-for')).toHaveCount(0);
  expect(await watched.all()).toEqual([]);
});

test('the rows with no description of a group are one line, and a web address shows only its hosts', async ({ page }) => {
  const file = pages().addresses;
  const watched = await watch(page, file);
  await open(page, file, '');
  await selectBox(page, 'web-address:nasa.gov');
  await expect(usedFor(page).locator('.count-chip')).toHaveText('2');
  const parts = usedFor(page).locator('.used-part:visible');
  await expect(parts).toHaveCount(0);
  const more = usedFor(page).locator('.used-more summary');
  await expect(more).toHaveText('2 files in app › src with no description yet');
  await expect(usedFor(page).locator('.used-more code')).toHaveText('app › src');
  // One click shows the two files (D1113).
  await more.click();
  await expect(parts).toHaveCount(2);
  await more.click();
  await expect(card(page).locator('.about .fact')).toHaveText(['host api.nasa.gov', 'host images-api.nasa.gov']);
  await expect(card(page).locator('.not-known li').last()).toHaveText('Whether the code calls this address in production. The map found the address as a text in the code.');
  // The box of level 1 shows the hosts, never a variable of another
  // service.
  await goTo(page, canonical({ open: null }, snapshot(file).homeOpen));
  await expect(page.locator('#map .box[data-part="web-address:nasa.gov"] div.summary')).toHaveText('host api.nasa.gov · host images-api.nasa.gov');
  // A service: the host first, then its own variable only.
  await selectBox(page, 'service:resend');
  await expect(card(page).locator('.about .fact')).toHaveText([
    'host api.resend.com', /^package resend /, 'variable that these files read RESEND_API_KEY',
  ]);
  await expect(usedFor(page).locator('.used-row')).toHaveCount(1);
  await expect(usedFor(page).locator('.used-row .no-description')).toHaveText('no description yet');
  await expect(usedFor(page).locator('.used-row .how')).toHaveText('package resend, address api.resend.com');
  expect(await watched.all()).toEqual([]);
});

test('the card lists the first 30 items, and the rest behind and N more', async ({ page }) => {
  const file = pages().nextLarge;
  const watched = await watch(page, file);
  await open(page, file, '');
  const app = snapshot(file).now.parts.find((part) => part.parent === null && part.role === 'app').name;
  await selectBox(page, app);
  const entries = card(page).locator('.entries');
  const total = await entries.locator('.entry').count();
  expect(total).toBeGreaterThanOrEqual(NEXT_PAGES);
  await expect(entries.locator('.count-chip')).toHaveText(String(total));
  await expect(entries.locator('.entry:not(details .entry)')).toHaveCount(30);
  const more = entries.locator('details summary');
  await expect(more).toHaveText(`and ${total - 30} more`);
  await expect(entries.locator('details .entry').first()).toBeHidden();
  await more.click();
  await expect(entries.locator('details .entry').first()).toBeVisible();
  await expect(entries.locator('details')).toHaveJSProperty('open', true);
  // A long row wraps under its label, never under its chip.
  const under = await entries.evaluate((section) => [...section.querySelectorAll('.entry-head')].filter((head) => {
    const chip = head.querySelector('.entry-badge').getBoundingClientRect();
    return [...head.querySelectorAll(':scope > :not(.entry-badge)')].some((item) => [...item.getClientRects()].some((r) => r.left < chip.right));
  }).length);
  expect(under).toBe(0);
  expect(await watched.all()).toEqual([]);
});

test('a card that opens or closes keeps the zoom; the picture moves so that the box and the head of the frame show beside the card', async ({ page }) => {
  const file = pages().services;
  const watched = await watch(page, file);
  await open(page, file, '');
  const viewBox = () => page.locator('#map').getAttribute('viewBox');
  const percent = () => page.locator('#percent').textContent();
  const before = await viewBox();
  const zoom = await percent();
  // The rightmost box: the card opens over it.
  const right = await page.locator('#map .box:not(.path-box, .open-folder)').evaluateAll((boxes) => boxes
    .map((box) => [box.getBoundingClientRect().right, box.dataset.part]).sort((a, b) => b[0] - a[0])[0][1]);
  await page.locator(`#map .box[data-part="${right}"]`).click();
  await expect(card(page)).toBeVisible();
  await expect.poll(viewBox).not.toBe(before);
  expect(await percent()).toBe(zoom);
  const stage = await page.locator('#stage').boundingBox();
  const left = (await card(page).boundingBox()).x;
  const box = await page.locator(`#map .box[data-part="${right}"] .shape`).boundingBox();
  expect(box.x).toBeGreaterThanOrEqual(stage.x);
  expect(box.x + box.width).toBeLessThanOrEqual(left);
  // The picture moved to the left, and the head of the frame stays at
  // the left side of the stage, complete.
  const head = await page.locator('#map .frame-head .text').boundingBox();
  const first = await page.locator('#map .box').evaluateAll((boxes) => Math.min(...boxes.map((own) => own.getBoundingClientRect().left)));
  expect(first).toBeLessThan(stage.x);
  expect(head.x).toBeGreaterThanOrEqual(stage.x);
  expect(head.x + head.width).toBeLessThanOrEqual(left);
  // The card closes: the picture fits the full width again, at the same zoom.
  await card(page).getByRole('button', { name: 'Close' }).click();
  await expect.poll(viewBox).toBe(before);
  // After the reader moved the picture, a card does not move it again.
  await page.click('#smaller');
  const width = (await viewBox()).split(' ')[2];
  await selectBox(page, 'service:stripe');
  await expect(card(page)).toBeVisible();
  expect((await viewBox()).split(' ')[2]).toBe(width);
  expect(await watched.all()).toEqual([]);
});

test('the line of facts says has for one part with no description', async ({ page }) => {
  const file = pages().services;
  await open(page, file, '');
  const problems = [];
  for (const { open: level } of snapshot(file).levels) {
    await goTo(page, canonical({ open: level }, snapshot(file).homeOpen));
    const text = await page.locator('#facts .facts-text').textContent();
    if (/\b1 of \d+ parts? have\b/.test(text) || /\b([02-9]|\d\d+) of \d+ parts has\b/.test(text)) problems.push(text);
  }
  expect(problems).toEqual([]);
});

for (const ground of ['ink', 'paper']) {
  test(`the automatic check on the addresses, the website line and the pages on ${ground}`, async ({ page }) => {
    const problems = [];
    for (const file of [pages().addresses, pages().website, pages().next]) {
      const data = complete(file);
      await open(page, file, '');
      if (ground === 'paper') await page.click('#ground [data-ground="paper"]');
      for (const { open: level, boxes } of shownLevels(data)) {
        for (const sel of [null, ...boxes.map((place) => place.part)]) {
          const text = canonical({ open: level, sel }, data.homeOpen);
          await goTo(page, text);
          for (const problem of await page.evaluate(inPage)) problems.push(`[${text}] ${problem}`);
        }
      }
    }
    expect(problems).toEqual([]);
  });
}
