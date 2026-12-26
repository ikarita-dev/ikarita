// Follow one address of a Next.js app (35c): the page, what it asks, the
// sign-in library and the gaps.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { pages, watch, open, encode } = require('../support/page');
const { NAME, ScratchRepo } = require('../support/repo');
const { serve, stop } = require('../support/serve');

const EXAMPLES = path.join(__dirname, '../../../testdata/examples');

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

test('an open folder that calls a service has no line to the database when none of its files on the way asks it', async ({ page }) => {
  await at(page, 'cycles', '/invoices/[id]');
  const lit = (from) => page.locator(`#map .line.on-way[data-from="${from}"][data-to="database:postgresql"]`);
  await expect(lit('js-folder:db')).toHaveCount(1);
  await expect(page.locator('#map .line[data-from="js-folder:lib"][data-to="database:postgresql"]')).toHaveCount(1);
  await expect(lit('js-folder:lib')).toHaveCount(0);
  // The session file of lib/ asks the database.
  await at(page, 'cycles', '/login');
  await expect(lit('js-folder:lib')).toHaveCount(1);
});

test('the list of the addresses never says that a page is no page', async ({ page }) => {
  await open(page, pages().cycles, 'sel=js-folder:app');
  await expect(page.locator('.card .route').first()).toBeVisible();
  await expect(page.locator('.card .route-hint, .card .route-page')).toHaveCount(0);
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

test('a package that the way does not follow is in one line, with no name of a helper', async ({ page }) => {
  await at(page, 'join', 'POST /api/log');
  await expect(page.locator('.card .way-packages')).toHaveText('It also uses packages that this way does not follow: @axiomhq/js.');
  await at(page, 'join', '/me');
  await expect(page.locator('.card .way-packages')).toHaveCount(0);
});

test('a line is dashed only when each step that uses it says "Perhaps"', async ({ page }) => {
  const line = (to) => page.locator(`#map .line.on-way[data-to="${to}"]`);
  await at(page, 'join', '/join');
  const mail = line('service:smtp');
  await expect(mail).toHaveCount(1);
  await expect(mail).toHaveClass(/approximate/);
  await expect(mail.locator('title')).toContainText('perhaps');
  // An action in `app/` writes a table for sure; in `lib/` only the sign-in
  // library perhaps does.
  const stores = await line('database:postgresql').evaluateAll((all) => all.map((own) => [own.dataset.from, own.matches('.approximate')]));
  expect(new Map(stores.map(([from, dashed]) => [from.split('/')[0].includes('app') || from.includes('app/') ? 'app' : 'lib', dashed]))).toEqual(new Map([['app', false], ['lib', true]]));
  await page.locator('.legend-button').click();
  await expect(page.locator('.legend')).toContainText('Each step that uses this line says Perhaps in the card.');
  await expect(page.locator('.legend')).not.toContainText('An approximate relation');
  // The normal picture says only how the map found the relation.
  await page.locator('.card').getByRole('button', { name: 'Close' }).click();
  await expect(page.locator('#map .line[data-to="service:smtp"]').and(page.locator('.approximate'))).toHaveCount(0);
  await expect(page.locator('.legend')).toContainText('An approximate relation');
});

// A page of the local server with one commit that changes `file`, or with the
// same change in no commit. `broken` is a manifest that the change breaks.
async function changed(page, run, { file, from, to, add = {}, longer = [], broken, repaired, inCommit = true }) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'follow-next-')));
  const repo = ScratchRepo.ofExample(scratch, 'cycles', 'js-next-workshop', 'cycles');
  for (const [name, text] of Object.entries(add)) {
    fs.mkdirSync(path.dirname(path.join(repo.root, name)), { recursive: true });
    fs.writeFileSync(path.join(repo.root, name), text);
  }
  const commit = (subject) => {
    repo.git(['add', '-A']);
    repo.git(['commit', '-q', '--allow-empty', '--no-verify', '-m', subject]);
  };
  commit('The app');
  const at = path.join(repo.root, file);
  const text = fs.readFileSync(at, 'utf8');
  expect(text).toContain(from);
  fs.writeFileSync(at, text.replace(from, () => to));
  for (const name of longer) fs.appendFileSync(path.join(repo.root, name), '\n// A word.\n');
  if (broken) fs.writeFileSync(path.join(repo.root, broken), `[package\n${add[broken]}`);
  if (inCommit) commit('A change');
  if (repaired) {
    fs.writeFileSync(path.join(repo.root, broken), add[broken]);
    for (const name of longer) fs.appendFileSync(path.join(repo.root, name), '// Again.\n');
    commit('A repair');
  }
  const id = repo.git(['rev-parse', 'HEAD']).trim().slice(0, 10);
  const server = await serve(repo, ['open', '--since', inCommit ? 'HEAD~1' : 'HEAD']);
  try {
    await page.goto(`${server.url}#view=change&commit=${inCommit ? id : 'now'}`);
    await run(server);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

test.describe('on the page of the local server', () => {
  test.use({ offline: false });

  const OTHER_PAGE = { file: 'app/login/actions.ts', from: 'redirect("/");', to: 'redirect("/bikes");' };

  test('the card of a change says nothing about what is different, and the page has Share', async ({ page }) => {
    await changed(page, async () => {
      const card = page.locator('.card');
      await expect(card).toContainText('A change');
      await page.waitForLoadState('networkidle');
      await expect(card.locator('.differs, .differs-same')).toHaveCount(0);
      await expect(card).not.toContainText(/No address uses another|same way/);
      await expect(page.locator('#share')).toHaveText('Share');
    }, OTHER_PAGE);
  });

  const DESK = path.join(EXAMPLES, 'rust-request-library/repo');
  const desk = () => Object.fromEntries(fs.readdirSync(DESK, { recursive: true }).filter((name) => fs.statSync(path.join(DESK, name)).isFile()).map((name) => [`desk/${name}`, fs.readFileSync(path.join(DESK, name), 'utf8')]));

  const NOT_COMPARED = 'The map does not compare the addresses of bike-workshop yet.';

  for (const inCommit of [true, false]) {
    const kind = inCommit ? 'a commit' : 'a change in no commit';
    const subject = inCommit ? 'A change' : 'Not committed yet';

    test(`${kind} that also changes a Rust app: the card says which addresses the map compared`, async ({ page }) => {
      const errors = [];
      page.on('pageerror', (error) => errors.push(String(error)));
      await changed(page, async () => {
        const card = page.locator('.card');
        await expect(card).toContainText(subject);
        await expect(card.locator('.differs .none-here')).toHaveText([
          'The map compared the addresses of library-desk: none uses another table, service or page. A rule can be different.',
          NOT_COMPARED,
        ]);
        await expect(card.locator('.differs .route-hint')).toHaveCount(inCommit ? 0 : 1);
        await expect(card).not.toContainText(/No address uses another|same way|The map compares/);
        expect(errors).toEqual([]);
      }, { ...OTHER_PAGE, add: desk(), longer: ['desk/src/loans/mod.rs'], inCommit });
    });

    test(`${kind} that also breaks the manifest of a Rust app: the card says only that it does not know`, async ({ page }) => {
      await changed(page, async () => {
        const card = page.locator('.card');
        await expect(card).toContainText(subject);
        await expect(card.locator('.differs .none-here')).toHaveText([
          `${NAME} could not read desk/Cargo.toml:1 after this change. So it does not know all differences here.`,
          NOT_COMPARED,
        ]);
        await expect(card.locator('.to-check')).toContainText(`${NAME} cannot read desk/Cargo.toml:1, so it does not know all addresses.`);
        await expect(card.locator('.differs-lost, .differs-new')).toHaveCount(0);
        await expect(card).not.toContainText(/No address uses another|no longer|The map found no address|The map compares/);
      }, { ...OTHER_PAGE, add: desk(), longer: ['desk/src/loans/mod.rs'], broken: 'desk/Cargo.toml', inCommit });
    });
  }

  test('the manifest of the Rust app is good again: the card says what the map could not read, and nothing about the addresses', async ({ page }) => {
    await changed(page, async () => {
      const card = page.locator('.card');
      await expect(card.locator('.differs-unread')).toHaveText(`${NAME} could not read desk/Cargo.toml:1 before this change. So it does not know all differences here.`);
      await expect(card.locator('.differs-lost, .differs-new')).toHaveCount(0);
      await expect(card).not.toContainText(/No address uses another|The map compares/);
    }, { ...OTHER_PAGE, add: desk(), longer: ['desk/src/loans/mod.rs'], broken: 'desk/Cargo.toml', repaired: true });
  });
});
