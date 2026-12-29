// Follow one address (35a): a click on an address shows only its way in
// the first picture, and the card says it in words.

const { test, expect } = require('../support/test');
const { pages, watch, open, encode } = require('../support/page');
const { ScratchRepo } = require('../support/repo');
const { serve, stop } = require('../support/serve');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const box = (page, part) => page.locator(`#map .box[data-part="${part}"]`);
const steps = (page) => page.locator('.card .way-words').allTextContents();
const at = (page, name, label) => open(page, pages()[name], `follow=${encode(label)}`);
const hash = (page) => page.evaluate(() => window.location.hash);
const percent = async (page) => parseInt(await page.locator('#percent').textContent(), 10);
const CLOSE = 'ANY /repairs/{id}/close';
const ON = '#map .box.on-way:not(.open-folder)';

// Each address of the two examples, by hand from the code.
const TABLES = {
  workshop: {
    'ANY /': ['reads bikes, repairs', 'index'],
    'ANY /bikes': ['reads bikes', 'search'],
    'ANY /bikes/{id}': ['reads bikes, repairs', 'view'],
    'ANY /export/{table}': ['', 'export'],
    'ANY /help': ['', 'help'],
    'ANY /repairs': ['reads repairs', 'index'],
    'ANY /repairs/add': ['writes bikes, repairs, spare_parts', 'add'],
    'ANY /repairs/{id}': ['reads bikes, members, repairs, spare_parts', 'view'],
    [CLOSE]: ['reads repairs; writes bikes, bills, repairs', 'close'],
    'ANY /repairs/{id}/delete': ['reads repairs; writes repairs, spare_parts', 'delete'],
  },
  theatre: {
    'GET /report': ['reads shows, ticket_sales', 'report'],
    'DELETE /tickets/{ticket}': ['reads tickets; writes log_entries, tickets', 'destroy'],
  },
};

for (const [name, addresses] of Object.entries(TABLES)) {
  test(`${name}: the card has the code and the tables that a person found`, async ({ page }) => {
    const watched = await watch(page, pages()[name]);
    for (const [label, [tables, method]] of Object.entries(addresses)) {
      await at(page, name, label);
      const all = await steps(page);
      expect(all[0], label).toMatch(/^(routes|web)\.php sends it to the code\.$/);
      expect(all[1], label).toMatch(new RegExp(`::${method} answers it\\.$`));
      const found = ['read', 'write'].map((word) => {
        const text = all.find((step) => step.startsWith(`It can ${word} `));
        const names = text && text.replace(/^It can \w+ /, '').replace(/(, in \w+::\w+)?\.$/, '').split(/, | and /).sort();
        return names && `${word}s ${names.join(', ')}`;
      });
      expect(found.filter(Boolean).join('; '), label).toBe(tables);
    }
    expect(await watched.all()).toEqual([]);
  });
}

test('a click on an address follows it: only its way is strong, with the real names', async ({ page }) => {
  await open(page, pages().workshop, 'sel=route-file:config/routes.php');
  const before = await percent(page);
  const places = () => page.locator('#map .box').evaluateAll((all) => all.map((item) => [item.dataset.part, item.getAttribute('transform')]));
  const [boxes, lines] = [await places(), await page.locator('#map .line:not(.quiet-line)').count()];
  await page.locator('.route-field').fill('https://bikes.example/repairs/42/close?x=1');
  await expect(page.locator('.route')).toHaveCount(1);
  await page.locator('.route-field').press('Enter');
  await expect(page.locator('.card h2')).toHaveText('/repairs/{id}/close');
  expect(await hash(page)).toBe(`#follow=${encode(CLOSE)}`);
  // No box moves.
  expect(await places()).toEqual(boxes);
  await expect(box(page, 'php-folder:src/Controller')).toContainText('RepairsController::close');
  await expect(box(page, 'php-folder:src/Controller').locator('.way-number')).toHaveText('2 3');
  await expect(box(page, 'database:mysql')).toContainText('writes');
  await expect(box(page, 'template-folder:templates/Repairs')).toContainText('view.php');
  await expect(box(page, 'php-folder:src/Service').locator('.way-number')).toHaveText('4');
  await expect(box(page, 'static-folder:webroot')).not.toHaveClass(/on-way/);
  // Only the lines of the first picture, and none with a box off the way.
  const shown = await page.locator('#map .line').evaluateAll((all) => all.filter((line) => getComputedStyle(line).display !== 'none').map((line) => [line.classList.contains('quiet-line'), line.dataset.from, line.dataset.to]));
  expect(shown.length).toBeGreaterThan(2);
  expect(shown.length).toBeLessThanOrEqual(lines);
  for (const [quiet, from, to] of shown) {
    expect(quiet).toBe(false);
    for (const part of [from, to]) await expect(box(page, part)).toHaveClass(/on-way/);
  }
  // The list closes and the way is left of the card (D1000).
  await expect(page.locator('#aside')).toBeHidden();
  expect(await percent(page)).toBeGreaterThanOrEqual(75);
  const card = await page.locator('.card').boundingBox();
  for (const own of await page.locator(`${ON} .shape`).all()) {
    const r = await own.boundingBox();
    expect(r.x).toBeGreaterThanOrEqual(0);
    expect(r.x + r.width).toBeLessThanOrEqual(card.x);
  }
  // Close brings both back.
  await page.locator('.card').getByRole('button', { name: 'Close' }).click();
  await expect(page.locator('#aside')).toBeVisible();
  await expect(page.locator('.card')).toBeHidden();
  expect(await percent(page)).toBe(before);
  expect(await hash(page)).toBe('');
  await expect(page.locator('#map.follows, #map .on-way')).toHaveCount(0);
  await page.goBack();
  await expect(page.locator('#map.follows')).toHaveCount(1);
});

test('the words on a line are true for the address', async ({ page }) => {
  const word = page.locator('#map .line-word.on-way[data-to="database:mysql"]');
  for (const [label, text] of [['ANY /bikes', 'reads'], ['ANY /repairs/add', 'writes'], [CLOSE, 'reads and writes']]) {
    await at(page, 'workshop', label);
    await expect(word).toHaveText(text);
  }
  await at(page, 'workshop', 'ANY /help');
  await expect(word).toHaveCount(0);
});

test('no text of a box on the way is cut, in each address', async ({ page }) => {
  for (const [name, addresses] of Object.entries(TABLES)) {
    for (const label of Object.keys(addresses)) {
      await at(page, name, label);
      const cut = await page.locator(`${ON} .way-lines div, ${ON} .label`).evaluateAll((all) => all.filter((item) => {
        const [r, outer] = [item.getBoundingClientRect(), item.closest('.text').getBoundingClientRect()];
        return r.bottom > outer.bottom + 0.5;
      }).map((item) => item.textContent));
      expect(cut, label).toEqual([]);
      // The name of the page is in the middle of its small box.
      const off = await page.locator('#map .item.small.on-way').evaluateAll((all) => all.flatMap((item) => {
        const middle = (node) => { const r = node.getBoundingClientRect(); return r.top + r.height / 2; };
        const text = item.querySelector('.item-text');
        const shape = item.querySelector('.shape');
        return text && middle(text) < shape.getBoundingClientRect().bottom && Math.abs(middle(text) - middle(shape)) > 1.5 ? [text.textContent] : [];
      }));
      expect(off, label).toEqual([]);
    }
  }
});

test('the card always says what the map does not follow, and a query with no known table', async ({ page }) => {
  await at(page, 'workshop', 'ANY /export/{table}');
  await expect(page.locator('.card .way')).toContainText('The map cannot name the table of 1 query.');
  await expect(page.locator('.card .not-known li').first()).toContainText('sign-in');
  await at(page, 'workshop', 'ANY /help');
  await expect(page.locator('.card .not-known li')).toHaveCount(8);
  await at(page, 'theatre', 'GET /report');
  await expect(page.locator('.card .way')).toContainText('The map finds no page. It can answer with data, or go to another address.');
});

test('the card names the tables that a query joins', async ({ page }) => {
  const way = page.locator('.card .way');
  await at(page, 'workshop', 'ANY /reports/month');
  await expect(way).toContainText('It can read bike_dealers, bills and repairs.');
  await expect(way).not.toContainText('cannot name');
  await at(page, 'workshop', 'ANY /reports/compare/{table}');
  await expect(way).toContainText('It can read repairs.');
  await expect(way).toContainText('The map cannot name the table of 1 query.');
});

const HOSTILE = ['<img src=x onerror=alert(1)>', '"><script>alert(1)</script>', 'GET /none', 'constructor', '__proto__', '', '\u202eGET /', 'x'.repeat(5000)];
test('an address that is not there is only text: the page says so and shows home', async ({ page }) => {
  const watched = await watch(page, pages().workshop);
  for (const label of HOSTILE) {
    await at(page, 'workshop', label);
    await expect(page.locator('#note')).toContainText(`This map cannot follow the address ${label}. The page shows home.`);
    await expect(page.locator('#note img, #note script, #map.follows')).toHaveCount(0);
    await expect(page.locator('.card')).toBeHidden();
    await expect(page.locator('#aside')).toBeVisible();
  }
  await open(page, pages().workshop, 'follow=%FF%FE');
  await expect(page.locator('#note')).toContainText('%FF%FE');
  // With another key, only the address counts.
  await open(page, pages().workshop, `view=impact&sel=database:mysql&follow=${encode(CLOSE)}&follow=x`);
  await expect(page.locator('.card h2')).toHaveText('/repairs/{id}/close');
  expect(await hash(page)).toBe(`#follow=${encode(CLOSE)}`);
  expect(await watched.all()).toEqual([]);
});

test('the keyboard and a screen reader follow an address and leave it', async ({ page }) => {
  await open(page, pages().workshop, 'sel=route-file:config/routes.php');
  const row = page.locator('.route', { hasText: '/repairs/{id}/close' });
  await row.focus();
  await row.press('Enter');
  await expect(page.locator('.card').getByRole('button', { name: 'Close' })).toBeFocused();
  await expect(page.locator('.card')).toHaveAttribute('aria-label', 'Card of the address /repairs/{id}/close');
  await expect(page.locator('#live')).toHaveText('Follows /repairs/{id}/close: 5 steps');
  await expect(box(page, 'php-folder:src/Controller')).toHaveAttribute('aria-label', /, step 2 and 3 of this address: RepairsController::close, reads repairs$/);
  await expect(page.locator('.card ol.way-steps > li')).toHaveCount(5);
  await page.keyboard.press('Escape');
  await expect(page.locator('#map.follows')).toHaveCount(0);
  await expect(box(page, 'php-folder:src/Controller')).not.toHaveAttribute('aria-label', /step/);
  // Back goes to the address again, and a box leaves it.
  await page.goBack();
  await expect(page.locator('.card h2')).toHaveText('/repairs/{id}/close');
  await expect(page.locator('#map.follows')).toHaveCount(1);
  await box(page, 'php-folder:src/Service').click();
  await expect(page.locator('#map.follows')).toHaveCount(0);
  await expect(page.locator('.card h2')).toHaveText('Service');
});

test('the methods of an address with different code have their own row', async ({ page }) => {
  await open(page, pages().theatre, 'sel=route-file:routes');
  const rows = page.locator('.route');
  await page.locator('.route-field').fill('/tickets/{ticket}');
  await expect(rows).toHaveCount(2);
  expect((await rows.locator('.route-method').allTextContents()).map((text) => text.trim()).sort()).toEqual(['DELETE', 'GET']);
});

test('a row of the addresses to check follows the address', async ({ page }) => {
  await open(page, pages().reading, 'view=change&sel=template-folder:templates/element');
  await page.locator('.to-check .route').first().click();
  await expect(page.locator('.card h2')).toHaveText('/books/{id}');
  await expect(page.locator('.way-step')).not.toHaveCount(0);
  await page.goBack();
  await expect(page.locator('.to-check')).toBeVisible();
});

for (const width of [1024, 390]) {
  test(`the way and its card at ${width} px`, async ({ page }) => {
    await page.setViewportSize({ width, height: 800 });
    await at(page, 'workshop', CLOSE);
    const card = await page.locator('.card').boundingBox();
    const first = await box(page, 'route-file:config/routes.php').boundingBox();
    expect(first.x).toBeGreaterThanOrEqual(0);
    if (width === 1024) expect(first.x + first.width).toBeLessThanOrEqual(card.x);
    else {
      expect(card.x + card.width).toBeLessThanOrEqual(width);
      expect(first.y + first.height).toBeLessThanOrEqual(card.y);
      expect(first.x + first.width).toBeLessThanOrEqual(width);
    }
    const body = page.locator('.card-body');
    expect(await body.evaluate((node) => node.scrollWidth - node.clientWidth)).toBe(0);
  });
}

test.describe('with the local server', () => {
  test.use({ offline: false });
  test('a page of the local server opens the place of a step at its line, and each other file', async ({ page }) => {
    const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'follow-')));
    const server = await serve(ScratchRepo.ofExample(scratch, 'workshop', 'php-cakephp-workshop', 'workshop'), ['open', `follow=${encode(CLOSE)}`]);
    try {
      await page.goto(server.url);
      await expect(page.locator('.card h2')).toHaveText('/repairs/{id}/close');
      await page.getByRole('button', { name: 'src/Controller/RepairsController.php:31' }).click();
      await expect(page.locator('.read')).toContainText('public function close');
      // The text is at the line, and the line is marked.
      await expect(page.locator('.read-numbers b')).toHaveText('31');
      await expect(page.locator('.read-numbers b')).toBeInViewport();
      // A place opens over the way; Escape goes back to the same address.
      await page.keyboard.press('Escape');
      await expect(page.locator('.card h2')).toHaveText('/repairs/{id}/close');
      // A folder of the other files opens to its files, each one a link.
      const passes = page.locator('.card .passes');
      await passes.locator('summary', { hasText: 'templates/layout/' }).click();
      await passes.getByRole('button', { name: 'templates/layout/default.php' }).click();
      await expect(page.locator('.read')).toContainText('templates/layout/default.php');
    } finally {
      await stop(server);
      fs.rmSync(scratch, { recursive: true, force: true });
    }
  });

  test('the card of an address with an open part says so, with the space of a section', async ({ page }) => {
    const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'follow-')));
    const server = await serve(ScratchRepo.ofExample(scratch, 'cakes', 'php-laravel-routes', 'cakes'), ['open']);
    try {
      await page.goto(`${server.url}#follow=${encode('GET /…/map')}`);
      const said = page.locator('.card-head + p');
      for (const theme of ['ink', 'paper']) {
        await page.setViewportSize({ width: 1280, height: 800 });
        await page.getByRole('button', { name: theme, exact: true }).click();
        for (const width of [1280, 390]) {
          await page.setViewportSize({ width, height: 800 });
          await expect(said).toHaveText('The map does not know the part of this address that it shows as “…”.');
          await expect(said).toBeInViewport();
          await expect(said).toHaveCSS('margin-top', '14px');
        }
      }
      await page.goto(`${server.url}#follow=${encode('GET /cakes')}`);
      await expect(page.locator('.card-head + p')).toHaveCount(0);
    } finally {
      await stop(server);
      fs.rmSync(scratch, { recursive: true, force: true });
    }
  });
});

// `Other files that it passes` of the card, on the picture (D1146).
test('a box that the address only passes is not pale, and has no number', async ({ page }) => {
  await at(page, 'memos', 'POST /v1/notes');
  const opacity = (part) => box(page, part).evaluate((node) => getComputedStyle(node).opacity);
  for (const name of ['db.py', 'deps.py']) {
    const helper = box(page, `python-file:board/src/board/${name}`);
    await expect(helper).toHaveClass(/passed/);
    await expect(helper).not.toHaveClass(/on-way/);
    await expect(helper.locator('.way-number')).toHaveCount(0);
    expect(await opacity(`python-file:board/src/board/${name}`)).toBe('1');
  }
  const others = page.locator('#map .box', { hasText: 'other files' });
  for (const quiet of [box(page, 'python-folder:board/src/board/routes'), others]) {
    await expect(quiet).not.toHaveClass(/passed|on-way/);
    expect(await quiet.evaluate((node) => getComputedStyle(node).opacity)).toBe('0.3');
  }
});

// The folder of the tables says nothing when it is the one of the code that answers.
test('a long list of tables has no folder when the code that answers asks for them', async ({ page }) => {
  await at(page, 'memos', 'GET /v1/all');
  const step = page.locator('.card .way-step', { hasText: 'notes_fts' });
  await expect(step).toContainText('polls');
  await expect(page.locator('.card .way-tables')).toHaveCount(0);
});
