// What each address does now that it did not do before (36b), in Chromium,
// Firefox and WebKit, with the local server: the lines in the card of a
// change, the signs in the picture of an address, and the card of a table.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { ScratchRepo } = require('../support/repo');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

const LENT = '    sqlx::query("INSERT INTO notices (member_id, body) VALUES ($1, \'lent\')").execute(&state.db).await?;\n';
const LEND = '    change(&state.db, Change::Lend { member, book }).await?;\n';
const WORDS = '-- What a member must read. <img src=x onerror="window.__hacked = 1">\n';

// The page of a small library with one commit for each kind of difference.
// `after` changes files that no commit has, `before` ones of the first commit.
async function shelf(page, run, after, before) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'differs-')));
  const repo = ScratchRepo.ofExample(scratch, 'desk', 'rust-request-library', 'desk');
  const change = (file, from, to) => {
    const at = path.join(repo.root, file);
    const text = fs.readFileSync(at, 'utf8');
    expect(text).toContain(from);
    fs.writeFileSync(at, text.replace(from, () => to));
  };
  const commit = (subject) => {
    repo.git(['add', '-A']);
    repo.git(['commit', '-q', '--no-verify', '-m', subject]);
    return repo.git(['rev-parse', 'HEAD']).trim();
  };
  const ids = {};
  change('migrations/0001_books.sql', 'CREATE TABLE notices (member_id bigint,', `${WORDS}CREATE TABLE notices (member_id bigint REFERENCES members,`);
  if (before) before(change);
  change('src/loans/mod.rs', LEND, LEND + LENT);
  ids.writes = commit('A member gets a notice');
  change('src/loans/mod.rs', '    change(&state.db, Change::GiveBack { loan }).await?;', '    if loan > 0 { change(&state.db, Change::GiveBack { loan }).await?; }');
  ids.rule = commit('A loan has a number');
  change('src/loans/mod.rs', LENT, '');
  ids.back = commit('No notice for a loan');
  change('src/loans/mod.rs', 'async fn lend', '// A book goes out.\n\n\nasync fn lend');
  ids.words = commit('Words for the code');
  change('src/admin.rs', '"/visits"', '"/visitors"');
  ids.route = commit('Visitors, not visits');
  if (after) after(change);
  const server = await serve(repo, ['open', '--since', 'HEAD~5']);
  const problems = await watch(page);
  await page.goto('about:blank');
  try {
    await run({ server, ids });
    expect(await problems()).toEqual([]);
    expect(await page.evaluate(() => window.__hacked)).toBe(undefined);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

const card = (page) => page.locator('.card');
const lines = async (page, part) => (await card(page).locator(`.${part} .differs-line`).allTextContents()).map((text) => text.trim());
const addresses = (page, part) => card(page).locator(`.${part} .route`).allTextContents();
const at = (server, id) => `${server.url}#view=change&commit=${id.slice(0, 10)}`;
const position = (page) => page.evaluate(() => decodeURIComponent(window.location.hash));

test('the card of a change has one line for each difference, and never says that an address is gone', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(at(server, ids.writes));
    await expect(card(page).locator('.differs h3')).toHaveText('Different now1');
    expect(await lines(page, 'differs')).toEqual(['+It can now write notices.']);
    expect(await addresses(page, 'differs')).toEqual(['POST /loans']);

    await page.goto(at(server, ids.rule));
    await expect(card(page).locator('.differs-same h3')).toHaveText('Changed, same way1');
    await expect(card(page).locator('.differs-same')).toContainText('A rule can be different.');
    expect(await addresses(page, 'differs-same')).toEqual(['DELETE /loans/{id}']);
    expect(await lines(page, 'differs-same')).toEqual(['~loans::give_back']);
    await expect(card(page).locator('.differs')).toHaveCount(0);

    await page.goto(at(server, ids.back));
    await expect(card(page).locator('.differs:not(.waits)')).toHaveCount(1);
    expect(await lines(page, 'differs')).toEqual(['−It no longer writes notices.']);

    // Only a comment and empty lines: no address is in a list.
    await page.goto(at(server, ids.words));
    await expect(card(page).locator('.differs')).toContainText('No address uses another table, service or page. A rule can be different.');

    await page.goto(at(server, ids.route));
    await expect(card(page).locator('.differs-lost')).toContainText('The map no longer finds');
    expect(await addresses(page, 'differs-lost')).toEqual(['GET /admin/visits']);
    expect(await addresses(page, 'differs-new')).toEqual(['GET /admin/visitors']);
    await expect(card(page)).not.toContainText(/\bgone\b/);
  });
});

test('work that is not committed says from which moment its code is', async ({ page }) => {
  await shelf(page, async ({ server }) => {
    await page.goto(at(server, 'now'));
    await expect(card(page).locator('.differs-line')).toHaveText('+It can now write notices.');
    await expect(card(page).locator('.differs .route-hint')).toHaveText(/^This is the code of \d\d?[:.]\d\d( [AP]M)?, when the map was made\.$/);
    await card(page).locator('.differs .route').click();
    await expect(card(page).locator('.differs-line')).toHaveText('+It can now write notices.');
    await expect(page.locator('#map .differs-row').first()).toBeVisible();
  }, (change) => change('src/loans/mod.rs', LEND, LEND + LENT));
});

test('the rest of the card shows before the answer, and a change that the reader passes is not asked', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    const asked = [];
    let answer;
    const wait = new Promise((resolve) => { answer = resolve; });
    await page.route('**/differs/*', async (route) => {
      asked.push(route.request().url().split('/').pop());
      await wait;
      await route.continue();
    });
    await page.goto(at(server, ids.route));
    await expect(card(page).locator('.waits')).toContainText('The map compares the addresses …');
    await expect(card(page).locator('.where')).toContainText('src/admin.rs');
    await expect.poll(() => asked).toEqual([ids.route]);
    // Two steps at once: the one in the middle has no request.
    await page.evaluate(() => {
      for (const name of ['Older', 'Older']) [...document.querySelectorAll('.card button')].find((node) => node.textContent === name).click();
    });
    await expect.poll(() => asked).toEqual([ids.route, ids.back]);
    answer();
    await expect(card(page).locator('.differs-line')).toHaveText('−It no longer writes notices.');
  });
});

test('an address in a change: the signs are on the picture, and the position keeps the change', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(at(server, ids.back));
    await card(page).locator('.differs .route').click();
    await expect(card(page).locator('h2')).toHaveText('POST /loans');
    await expect(card(page).locator('.differs-line')).toHaveText('−It no longer writes notices.');
    await expect(page.locator('#note')).toHaveText('Only this change is marked: No notice for a loan');
    expect(await position(page)).toBe(`#view=change&commit=${ids.back.slice(0, 10)}&follow=POST /loans`);
    const signs = page.locator('#map .differs-row');
    await expect(signs.first()).toBeVisible();
    expect([...new Set(await signs.allTextContents())]).toEqual(expect.arrayContaining(['− writes notices']));
    // The way of the address stays complete: the rule of 38a is weaker.
    const way = await page.locator('#map .box.on-way').evaluateAll((boxes) => boxes.map((box) => getComputedStyle(box).opacity));
    expect(new Set(way)).toEqual(new Set(['1']));
    await page.reload();
    await expect(card(page).locator('.differs-line')).toHaveText('−It no longer writes notices.');
    await expect(signs.first()).toBeVisible();
    // The older change has a use that a later one took away.
    await page.goto(at(server, ids.writes));
    await card(page).locator('.differs .route').click();
    await expect(card(page).locator('.differs')).toContainText('A later change is different again. The picture shows the code of now.');
    await expect(page.locator('#map .differs-row')).not.toContainText(['+ writes']);
    // Close goes back to the change.
    await card(page).getByRole('button', { name: 'Close' }).click();
    await expect(card(page).locator('h2')).toHaveText('A member gets a notice');
  });
});

test('the name of a table shows where it is made, the words of its author, and who uses it', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(at(server, ids.writes));
    const name = card(page).locator('.differs .table-link').first();
    await name.click();
    const table = card(page).locator('.table-card');
    await expect(table.locator('p.table-made')).toHaveText('Made in migrations/0001_books.sql:6');
    await expect(table.locator('.table-words')).toContainText('What a member must read. <img');
    await expect(table.locator('.table-words')).toContainText('From the comment above it');
    // First what the table is for, then where it is made.
    await expect(table.locator('.table-name + .table-words + .table-keys + .table-made')).toHaveCount(1);
    // The columns of the migrations, and a query that the person pastes.
    await expect(table.locator('.table-column').first()).toHaveText('member_idbigint');
    await expect(table.locator('.table-columns .none-here')).toHaveCount(0);
    await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: async (text) => { window.__copied = text; } } }));
    await table.getByRole('button', { name: 'Copy query' }).click();
    await expect(table.locator('.table-copy')).toHaveText('Copied');
    expect(await page.evaluate(() => window.__copied)).toBe('SELECT member_id, body\nFROM notices\nLIMIT 20;');
    await expect(table.locator('.table-copy')).toHaveText('Copy query', { timeout: 4000 });
    // A browser that does not copy shows the query.
    await page.evaluate(() => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: undefined }));
    await table.locator('.table-copy').click();
    await expect(table.locator('.table-query')).toContainText('FROM notices');
    await expect(table.locator('.table-users').nth(0)).toContainText('POST /members/{id}/remind');
    await expect(table.locator('.table-users').nth(1)).toContainText('The map found none.');
    await expect(name).toHaveAttribute('aria-expanded', 'true');
    await table.locator('.place').first().click();
    await expect(page.locator('.read-body')).toContainText('CREATE TABLE notices');
    await page.keyboard.press('Escape');
    await name.click();
    await expect(table).toHaveCount(0);
    // Also in the card of an address with no change.
    await page.goto(`${server.url}#follow=${encodeURIComponent('GET /books/{id}')}`);
    await expect(card(page).locator('.differs')).toHaveCount(0);
    await card(page).locator('.way-step .table-link').first().click();
    await expect(table).toContainText('Made in migrations/0001_books.sql');
    await expect(table.locator('.table-name + .none-here')).toHaveText('The map found no comment about this table.');
    await expect(table.locator('.table-words')).toHaveCount(0);
  });
});

test('the card of a table leads to the tables that a foreign key joins with it', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(at(server, ids.writes));
    const name = card(page).locator('.differs .table-link').first();
    await name.click();
    const table = card(page).locator('.table-card');
    const keys = table.locator('.table-keys > div');
    await expect(keys).toHaveText(['Points to members']);
    // Under the words, over the place.
    await expect(table.locator('.table-words + .table-keys + .table-made')).toHaveCount(1);
    await table.getByRole('button', { name: 'members', exact: true }).click();
    await expect(table).toHaveCount(1);
    await expect(table).toBeFocused();
    await expect(table.locator('.table-name')).toHaveText('members');
    // The other table is said once, and the table itself is not in the count.
    await expect(keys.nth(0)).toHaveText('Points to itself');
    await expect(keys.nth(1)).toContainText('6 tables point to it: by_0, by_1, by_2, by_3');
    await expect(table.locator('.table-keys .none-here')).toHaveCount(0);
    await table.locator('.table-keys summary').click();
    await expect(keys.nth(1).locator('details')).toHaveText('+2 moreby_4, notices');
    // A table that no address uses has its card too.
    await table.getByRole('button', { name: 'by_4', exact: true }).click();
    await expect(table.locator('.table-name')).toHaveText('by_4');
    await expect(keys).toHaveText(['Points to members']);
    await expect(table.locator('.table-users').nth(0)).toContainText('The map found none.');
    // The name that opened the card closes it.
    await name.click();
    await expect(table).toHaveCount(0);
  }, null, (change) => {
    const more = [0, 1, 2, 3, 4].map((at) => `CREATE TABLE by_${at} (member_id bigint REFERENCES members);\n`).join('');
    change('migrations/0002_fines.sql', 'ALTER TABLE', `${more}ALTER TABLE members ADD COLUMN friend bigint REFERENCES members, ADD COLUMN best bigint REFERENCES members (id);\nALTER TABLE`);
  });
});

test('a foreign key that is not certain is not in the card, and the card says it', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(at(server, ids.writes));
    await card(page).locator('.differs .table-link').first().click();
    const table = card(page).locator('.table-card');
    await expect(table.locator('.table-keys')).toHaveText('The list of the tables that it points to, or that point to it, can be incomplete.');
  }, null, (change) => {
    change('migrations/0002_fines.sql', 'ALTER TABLE', 'DO $$ BEGIN IF true THEN ALTER TABLE notices DROP CONSTRAINT notices_member_id_fkey; END IF; END $$;\nALTER TABLE');
  });
});
