// Follow one address of a Rust app (35a, step C): the card and the picture,
// with the tables that a person found in the code.

const { test, expect } = require('@playwright/test');
const { pages, watch, open, encode } = require('../support/page');

const words = (page) => page.locator('.card .way-words').allTextContents();
const at = (page, name, label) => open(page, pages()[name], `follow=${encode(label)}`);

// Each address of the library, by hand from the code: the words of the card
// for its tables, and its page.
const ADDRESSES = {
  'ANY /*': ['', 'not_found.html'],
  'DELETE /loans/{id}': ['read members; write fines, loans', ''],
  'GET /': ['', ''],
  'GET /admin/export/{table}': ['open 1', ''],
  'GET /admin/late': ['read loans, members', ''],
  'GET /admin/visits': ['read visits', ''],
  'GET /books': ['read books', 'books/list.html'],
  'GET /books/{id}': ['read books, fines, loans', 'books/show.html'],
  'GET /members': ['read members', 'members/list.html'],
  'POST /books': ['read members; write books', ''],
  'POST /books/search': ['read books', ''],
  'POST /loans': ['read members; write fines, loans', ''],
  'POST /members/{id}/remind': ['read members; perhaps write notices', ''],
};

const tablesOf = (all) => all.flatMap((text) => {
  const found = /^(Perhaps it|It) can (read|write) (.+?)(, in \S+)?\.$/.exec(text);
  const gap = /cannot name the table of (\d+)/.exec(text);
  if (gap) return [`open ${gap[1]}`];
  return found ? [`${found[1] === 'It' ? '' : 'perhaps '}${found[2]} ${found[3].split(/, | and /).sort().join(', ')}`] : [];
}).join('; ');

test('the card has the tables and the page that a person found, for each address', async ({ page }) => {
  const watched = await watch(page, pages().desk);
  for (const [label, [tables, shown]] of Object.entries(ADDRESSES)) {
    await at(page, 'desk', label);
    const all = await words(page);
    expect(all[0], label).toMatch(/ sends it to the code\.$/);
    expect(tablesOf(all), label).toBe(tables);
    expect(all.at(-1), label).toContain(shown ? `can show ${shown}` : 'The map finds no page.');
    await expect(page.locator('.card .not-known li').first()).toBeVisible();
  }
  expect(await watched.all()).toEqual([]);
});

test('the file that only joins the routers is in step 1, and its box has the number', async ({ page }) => {
  await at(page, 'clinic', 'POST /visits/{id}/close');
  expect((await words(page))[0]).toBe('main.rs joins it, http.rs sends it to the code.');
  await expect(page.locator('.way-step').first().locator('.way-place')).toHaveText([/^src\/main\.rs\s*$/, /^src\/visits\/http\.rs:\d+\s*$/]);
  await expect(page.locator('#map .box.on-way:not(.open-folder)', { hasText: 'main.rs' }).locator('.way-number')).toHaveText('1');
});

test('many tables stand in a list by folder, the ones that the address writes first', async ({ page }) => {
  await at(page, 'clinic', 'POST /visits/{id}/close');
  const step = page.locator('.way-step', { hasText: 'It can read' });
  await expect(step.locator('.way-words')).toContainText('It can read 8 tables.');
  await expect(step.locator('.way-tables li')).toHaveText([/^visits\/: visits, .+ and \w+$/, /^ledger\/: bookings and accounts$/]);
  await expect(page.locator('.way-step', { hasText: 'It can write' }).locator('.way-words')).toHaveText('It can write visits and bookings.');
});

test('a service that the file names is "perhaps"', async ({ page }) => {
  await at(page, 'clinic', 'POST /visits/{id}/close');
  expect(await words(page)).toContain('Perhaps it can call Stripe.');
});

test('an app that writes no text of SQL: the card says why no table shows', async ({ page }) => {
  const library = 'This app asks its database with diesel: the map reads only the text of SQL.';
  await at(page, 'plants', 'GET /plants');
  expect(await words(page)).toContain(`The map cannot name the table of 1 query. Perhaps it uses some. ${library}`);
  // An address with no query that the map sees.
  await at(page, 'plants', 'GET /up');
  expect(await words(page)).toContain(`The map finds no table. Perhaps it uses some. ${library}`);
});

test('each strong line is between two boxes of the way, and no text is cut', async ({ page }) => {
  for (const [name, label] of [['clinic', 'POST /visits/{id}/close'], ...Object.keys(ADDRESSES).map((own) => ['desk', own])]) {
    await at(page, name, label);
    const wrong = await page.evaluate(() => {
      const shown = (node) => getComputedStyle(node).display !== 'none';
      const lines = [...document.querySelectorAll('#map .line.on-way')].filter(shown);
      const quiet = lines.filter((line) => [line.dataset.from, line.dataset.to].some((part) => part && !document.querySelector(`#map .on-way[data-part="${CSS.escape(part)}"]`)));
      const cut = [...document.querySelectorAll('#map .box.on-way:not(.open-folder) :is(.way-lines div, .label)')].filter((item) => {
        const outer = item.closest('.text')?.getBoundingClientRect();
        return outer && item.getBoundingClientRect().bottom > outer.bottom + 0.5;
      });
      return [...quiet.map((line) => `${line.dataset.from} -> ${line.dataset.to}`), ...cut.map((item) => item.textContent)];
    });
    expect(wrong, label).toEqual([]);
  }
});
