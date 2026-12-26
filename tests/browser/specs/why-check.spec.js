// "Addresses to check" on the card of a change (36a), in Chromium, Firefox
// and WebKit: what the map says when no address uses the change, when it does
// not follow the App yet, and when a change has no code; and that the numbers
// of the title, of the box and of the row `+n more` are of one unit.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { EXAMPLES, ScratchRepo } = require('../support/repo');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

const RUST = 'rust-request-library';
const RAILS = 'ruby-rails-workshop';
const DJANGO = 'python-django-shop';
const NEXT = 'js-next-workshop';
const NONE = 'The map found no address that uses this change.';
const NOT_KNOWN = 'The map does not know the addresses for this framework yet.';

// The page of a repository with an example in each folder, and one commit
// for each list of files, the last one first in the list of the changes.
async function changes(page, examples, commits, run) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'why-check-')));
  const repo = new ScratchRepo(scratch, 'desk', 'desk');
  for (const [folder, example] of Object.entries(examples)) fs.cpSync(path.join(EXAMPLES, example, 'repo'), path.join(repo.root, folder), { recursive: true });
  repo.commitAll();
  for (const files of commits) {
    for (const file of files) {
      fs.mkdirSync(path.dirname(path.join(repo.root, file)), { recursive: true });
      fs.appendFileSync(path.join(repo.root, file), /\.(rs|tsx?)$/.test(file) ? '// one\n' : '# one\n');
    }
    repo.git(['add', '-A']);
    repo.git(['commit', '-q', '--no-verify', '-m', files.join(' ')]);
  }
  const server = await serve(repo, ['open', '--since', `HEAD~${commits.length}`]);
  const problems = await watch(page);
  await page.goto('about:blank');
  try {
    await page.goto(`${server.url}#view=change`);
    await expect(page.locator('.why-row')).toHaveCount(commits.length);
    await run(async (files) => {
      const all = page.getByRole('button', { name: 'All changes' });
      if (await all.count() > 0) await all.click();
      await page.locator('.why-row').nth(commits.length - 1 - commits.indexOf(files)).click();
      await expect(page.locator('.card h2')).toHaveText(files.join(' '));
    });
    expect(await problems()).toEqual([]);
  } finally {
    await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

const section = (page) => page.locator('.card .to-check');
const lines = (page) => section(page).locator('.none-here').allTextContents();

// The map has no way of an address for Rails and Next.js yet: the card has no
// empty part about it (36b), also not while it waits.
async function hasNoDifferences(page) {
  const asked = [];
  page.on('request', (request) => request.url().includes('/differs/') && asked.push(request.url()));
  await page.evaluate(() => {
    window.__parts = 0;
    new MutationObserver(() => { window.__parts += document.querySelectorAll('.card .differs').length; }).observe(document.body, { childList: true, subtree: true });
  });
  return async () => {
    // Longer than the pause before the page asks.
    await page.waitForTimeout(400);
    expect(asked).toEqual([]);
    expect(await page.evaluate(() => window.__parts)).toBe(0);
  };
}

test('the map follows the App: a change that no address uses says so', async ({ page }) => {
  const report = ['src/report.rs'];
  await changes(page, { '.': RUST }, [report], async (choose) => {
    await choose(report);
    expect(await lines(page)).toEqual([NONE]);
    await expect(section(page).locator('.route')).toHaveCount(0);
    // The picture has the way of the requests, and none goes to this file.
    await expect(page.locator('.card .where .why-alone')).toHaveText('no line here');
    await expect(page.locator('#map .box[data-part="module:library-desk::report"] > title')).toHaveText(/: no line here$/);
  });
});

// `apps/` is a box that holds two Apps (20a), so the row of an App
// and its box are two objects.
test('the manifest of an App gives the line, and with a second file of this App still one line', async ({ page }) => {
  const manifest = ['apps/desk/Cargo.toml'];
  const both = ['apps/desk/Cargo.toml', 'apps/desk/src/report.rs'];
  await changes(page, { 'apps/desk': RUST, 'apps/shop': RAILS, site: DJANGO }, [manifest, both], async (choose) => {
    for (const files of [manifest, both]) {
      await choose(files);
      expect(await lines(page), files.join()).toEqual([NONE]);
    }
  });
});

test('the map does not follow the App yet: the card says that it does not know, and no box says that its line is missing', async ({ page }) => {
  const [model, view] = [['customers/models.py'], ['docs/views.py']];
  await changes(page, { '.': DJANGO }, [model, view], async (choose) => {
    const none = await hasNoDifferences(page);
    for (const files of [model, view]) {
      await choose(files);
      expect(await lines(page)).toEqual([NOT_KNOWN]);
      await expect(page.locator('#map .box.marked').first()).toBeVisible();
      await expect(page.locator('.why-alone')).toHaveCount(0);
      expect(await page.locator('#map').textContent()).not.toContain('no line here');
    }
    await none();
  });
});

// The map follows the requests of Rails, and it has no way of one address yet.
test('a Rails app: the card has the addresses to check, and no part Different now', async ({ page }) => {
  const [model, view, service, unused] = [['app/models/bike.rb'], ['app/views/bikes/show.html.erb'], ['app/services/take_payment.rb'], ['app/models/unused.rb']];
  const line = (from, to) => page.locator(`#map .line[data-from="${from}"][data-to="${to}"]`);
  await changes(page, { '.': RAILS }, [model, view, service, unused], async (choose) => {
    const none = await hasNoDifferences(page);
    for (const files of [model, view]) {
      await choose(files);
      await expect(section(page).locator('.route').first()).toBeVisible();
      expect(await lines(page)).toEqual([]);
      await expect(section(page).locator('.count-chip')).toHaveText(/^\d+ of 27 routes$/);
      // The way goes to the change, with few addresses and with many.
      await expect(page.locator('.why-alone')).toHaveCount(0);
      await expect(line('route-file:config/routes.rb', 'ruby-folder:app/controllers')).toBeVisible();
    }
    await expect(line('ruby-folder:app/controllers', 'template-folder:app/views')).toBeVisible();
    // One line to views/, and not one more to bikes/ in it.
    await expect(line('ruby-folder:app/controllers', 'template-folder:app/views/bikes')).toBeHidden();
    await choose(model);
    await expect(line('ruby-folder:app/controllers', 'ruby-folder:app/models')).toBeVisible();
    await expect(line('ruby-folder:app/controllers', 'template-folder:app/views')).toBeHidden();
    await choose(service);
    await expect(line('ruby-folder:app/controllers', 'ruby-folder:app/services')).toBeVisible();
    await expect(page.locator('.why-alone')).toHaveCount(0);
    await choose(unused);
    expect(await lines(page)).toEqual([NONE]);
    await expect(page.locator('.card')).not.toContainText('does not know the addresses');
    await none();
  });
});

test('a change of only documents, tests, CI or files of the top folder has no addresses to check', async ({ page }) => {
  const quiet = [['docs/start.md'], ['tests/desk.rs'], ['.github/workflows/ci.yml'], ['Cargo.lock']];
  await changes(page, { '.': RUST }, quiet, async (choose) => {
    for (const files of quiet) {
      await choose(files);
      await expect(page.locator('.card .where')).toBeVisible();
      await expect(section(page), files[0]).toHaveCount(0);
    }
  });
});

test('two Apps, one followed and one not: the App of the changed files decides, and both speak when both changed', async ({ page }) => {
  const [rust, django, both, reached] = [['desk/src/report.rs'], ['shop/customers/models.py'], ['desk/src/report.rs', 'shop/customers/models.py'], ['desk/src/loans/mod.rs', 'shop/customers/models.py']];
  await changes(page, { desk: RUST, shop: DJANGO }, [rust, django, both, reached], async (choose) => {
    await choose(rust);
    expect(await lines(page)).toEqual([NONE]);
    await expect(page.locator('.card .differs')).toHaveCount(1);
    await choose(django);
    expect(await lines(page)).toEqual([NOT_KNOWN]);
    await expect(page.locator('.card .differs')).toHaveCount(0);
    await choose(both);
    expect(await lines(page)).toEqual([`library-desk: ${NONE}`, `shop: ${NOT_KNOWN}`]);
    await choose(reached);
    expect(await lines(page)).toEqual([`shop: ${NOT_KNOWN}`]);
    expect(await section(page).locator('.route').count()).toBeGreaterThan(0);
    // The routes of the other App are not in the number.
    await expect(section(page).locator('.count-chip')).toHaveText('2 of 12 routes');
  });
});

test('an App whose folders are its addresses: the card has the addresses, and the way goes through the open folder', async ({ page }) => {
  const [lib, layout, unused] = [['lib/payments.ts'], ['app/layout.tsx'], ['lib/unused.ts']];
  const line = (from, to) => page.locator(`#map .line[data-from="${from}"][data-to="${to}"]`);
  await changes(page, { '.': NEXT }, [lib, layout, unused], async (choose) => {
    const none = await hasNoDifferences(page);
    await choose(lib);
    await expect(section(page).locator('.count-chip')).toHaveText('2 of 12 routes');
    expect((await numbers(page)).first).toEqual(['/api/payments', '/invoices/[id]']);
    await expect(line('js-folder:app', 'js-folder:lib').first()).toHaveClass(/why-near/);
    await expect(line('js-folder:app', 'js-folder:db').first()).not.toHaveClass(/why-near/);
    await expect(page.locator('.why-alone')).toHaveCount(0);
    await none();
    // The layout is in the folder where the lines start.
    await choose(layout);
    const own = await numbers(page);
    expect(own.first).toHaveLength(6);
    expect(own.title).toBe(6 + own.more);
    expect(own.rest).toHaveLength(own.more);
    await expect(page.locator('.why-alone')).toHaveCount(0);
    await choose(unused);
    expect(await lines(page)).toEqual([NONE]);
    // lib/ is open, and the file is behind its last row: the row says it.
    await expect(page.locator('#map .more-row')).toHaveText('+1 more, changed inside');
    await expect(page.locator('.card .where')).toContainText('lib/unused.ts');
  });
});

test('a repository with a Rust App too: "can" stands only in the card of a change that a Rust address reaches', async ({ page }) => {
  const [next, both] = [['web/lib/mail.ts'], ['web/lib/mail.ts', 'desk/src/loans/mod.rs']];
  await changes(page, { web: NEXT, desk: RUST }, [next, both], async (choose) => {
    await choose(next);
    await expect(section(page).locator('.route-hint')).toHaveText('Each of these routes uses lib/mail.ts.');
    await choose(both);
    await expect(section(page).locator('.route-hint')).toContainText('can use one of the 2 changed files');
    // An address that the map can follow opens its way from here too.
    await section(page).getByTitle('Follow this address').first().click();
    await expect(page).toHaveURL(/follow=/);
  });
});

// GET and POST of `/books` run other code: two rows and one address.
async function numbers(page) {
  const paths = async (where) => section(page).locator(where).evaluateAll((all) => {
    const words = (row) => row.querySelector('span').textContent.replace(row.querySelector('.route-method')?.textContent ?? '', '');
    return [...new Set(all.map(words))];
  });
  const number = async (where) => Number(/\d+/.exec((await section(page).locator(where).allTextContents())[0] || '0')[0]);
  return {
    title: await number('.count-chip'), more: await number('summary'),
    rows: await section(page).locator('.route').count(),
    first: await paths(':scope > .route-group .route, :scope > .route'), rest: await paths('details .route'),
  };
}

test('the title, the box and the row "+n more" count addresses, on the card of a change and in Impact', async ({ page }) => {
  const many = ['src/admin.rs', 'src/books/pages.rs', 'src/loans/mod.rs', 'src/members/store.rs'];
  await changes(page, { '.': RUST }, [many], async (choose) => {
    await choose(many);
    const own = await numbers(page);
    expect(own.first).toHaveLength(6);
    expect(own.more).toBeGreaterThan(0);
    expect(own.rest).toHaveLength(own.more);
    expect(own.title).toBe(6 + own.more);
    expect(own.first.concat(own.rest).sort()).toEqual([...new Set(own.first.concat(own.rest))].sort());
    // More rows than addresses: the number is not the one of the rows.
    expect(own.rows).toBeGreaterThan(own.title);
    // The box of `books/` and its card in the two views have one number.
    const books = page.locator('#map .box[data-part="module:library-desk::books"]');
    const count = async () => Number(/^\d+/.exec(await books.locator('.route-count').textContent())[0]);
    const inChange = await count();
    await books.locator('span.label').click();
    expect((await numbers(page)).title).toBe(inChange);
    await page.locator('[data-view=impact]').click();
    const impact = await numbers(page);
    expect(impact.first).toContain('/books');
    expect(impact.rows).toBeGreaterThan(impact.title);
    expect(impact.title).toBe(impact.first.length + impact.more);
    expect(await count()).toBe(impact.title);
  });
});
