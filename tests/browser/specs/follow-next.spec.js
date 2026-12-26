// Follow one address of a Next.js app (35c): the page, what it asks, the
// sign-in library and the gaps.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, encode } = require('../support/page');

const at = (page, name, label) => open(page, pages()[name], `follow=${encode(label)}`);
// Each step as one text.
const steps = (page) => page.locator('.card .way-step').evaluateAll((all) => all.map((step) => [...step.querySelectorAll('.way-words')].map((own) => own.textContent).join(' ')));
const LIT = '#map .box.on-way:not(.open-folder)';

// By hand from the code of the example.
const WAYS = {
  '/': ['page.tsx shows the page.', 'It can read repairs, in openRepairs.'],
  '/login': ['page.tsx shows the page.', 'It can run login on the server. It can read mechanics, in openSession. It can write sessions, in openSession.'],
  '/invoices/[id]': ['page.tsx shows the page.', 'It can read invoices, in invoiceById.', 'It can run payInvoice on the server. It can read invoices, in invoiceById. It can call Stripe, through paymentPage.'],
  '/bikes': ['page.tsx shows the page.', 'It can read bikes, in allBikes.', 'It can ask GET /api/bikes. It can read bikes, in bikesLike.'],
  'GET /api/bikes': ['route.ts sends it to the code.', 'GET answers it.', 'It can read bikes, in bikesLike.'],
};

test('the card has the page, what it asks and the tables of each one', async ({ page }) => {
  const watched = await watch(page, pages().cycles);
  for (const [label, expected] of Object.entries(WAYS)) {
    await at(page, 'cycles', label);
    expect(await steps(page), label).toEqual(expected);
    await expect(page.locator('.card .not-known li').first()).toBeVisible();
  }
  expect(await watched.all()).toEqual([]);
});

test('two actions of one page keep their own tables, and the library is only perhaps', async ({ page }) => {
  await at(page, 'join', '/join');
  const all = await steps(page);
  expect(all).toHaveLength(5);
  const of = (text) => all.find((own) => own.startsWith(text));
  expect(of('It can run askLink on the server.')).toMatch(/It can read customers\.$/);
  expect(of('It can run join on the server.')).toMatch(/It can write (bikes and customers|customers and bikes)\.$/);
  expect(of('Perhaps Better Auth then uses its own tables.')).toMatch(/Perhaps it can read and write (mechanics and sessions|sessions and mechanics)\.$/);
  expect(of('Perhaps Better Auth then runs sendMagicLink.')).toMatch(/Perhaps it can call SMTP\.$/);
  // The e-mail server and the files before it are lit.
  await expect(page.locator(LIT, { hasText: 'SMTP' })).toHaveCount(1);
});

test('a page that only asks who is there never sends an e-mail', async ({ page }) => {
  await at(page, 'join', '/me');
  expect(await steps(page)).toEqual(['page.tsx shows the page.', 'The map finds no table. Perhaps it uses some.']);
  await expect(page.locator(LIT, { hasText: 'SMTP' })).toHaveCount(0);
});

test('a way with a gap says it and does not look complete', async ({ page }) => {
  await at(page, 'join', 'GET /api/far');
  expect(await steps(page)).toContain('It asks an address that the map cannot tell.');
});
