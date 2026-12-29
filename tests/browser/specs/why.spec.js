// Where and why (36a), in Chromium, Firefox and WebKit, with the local
// server: the commits since the compared point with the words of their
// messages, one commit on the picture, its address, and what never leaves
// the computer.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { NAME, AUTHOR, ScratchRepo } = require('../support/repo');
const { PACKETS } = require('../support/request');
const { write } = require('../support/write');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

const HOSTILE = '<img src=x onerror="window.__hacked = 1">';
const REASON = `A reader got a fine for a book that came back in time. ${HOSTILE}`;

// The page of a small Rust app with four commits after the compared point and
// a file that is not committed.
async function shelf(page, run, { open = true } = {}) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'why-')));
  const repo = ScratchRepo.ofExample(scratch, 'desk', 'rust-request-library', 'desk');
  const change = (file, words) => {
    fs.mkdirSync(path.dirname(path.join(repo.root, file)), { recursive: true });
    fs.appendFileSync(path.join(repo.root, file), words);
  };
  const commit = (day, ...message) => {
    repo.env.GIT_AUTHOR_DATE = `${day}T10:00:00Z`;
    repo.git(['add', '-A']);
    repo.git(['commit', '-q', '--no-verify', ...message.flatMap((text) => ['-m', text])]);
    return repo.git(['rev-parse', 'HEAD']).trim();
  };
  const ids = {};
  change('src/loans/mod.rs', '// one\n');
  ids.loans = commit('2026-01-02', `fix(loans): ${HOSTILE} no fine in time`, REASON, 'Signed-off-by: B <b@example.com>');
  change('src/clock.rs', '// one\n');
  ids.clock = commit('2026-01-02', 'Use one clock');
  change('README.md', '# The desk\n');
  ids.words = commit('2026-01-03', 'docs: how to start', 'A new person did not know the first step.');
  change('src/members/store.rs', '// one\n');
  ids.members = commit('2026-01-03', 'Members keep their books', 'The list was empty after a change of the name.');
  if (open) change('src/books/pages.rs', '// one\n');
  const server = await serve(repo, ['open', '--since', 'HEAD~4']);
  const problems = await watch(page);
  // The next server can have the same address.
  await page.goto('about:blank');
  try {
    await run({ repo, server, ids });
    expect(await problems()).toEqual([]);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

const rows = (page) => page.locator('.why-row');
const card = (page) => page.locator('.card');
const marked = (page) => page.locator('#map .box.marked').evaluateAll((all) => all.map((item) => item.dataset.part).sort());
const hash = (page) => page.evaluate(() => window.location.hash);
const key = (id) => id.slice(0, 10);

test('Change lists the commits, newest first, with the reason in the words of the message', async ({ page }) => {
  await shelf(page, async ({ server }) => {
    await page.goto(`${server.url}#view=change`);
    await expect(rows(page)).toHaveCount(5);
    await expect(card(page).locator('h2')).toHaveText('5 changes');
    await expect(card(page).locator('.why-hint')).toContainText(`${NAME} writes none of them`);
    expect(await card(page).locator('h4').allTextContents()).toEqual(['Now', '2026-01-03', '2026-01-02']);
    const texts = await rows(page).evaluateAll((all) => all.map((row) => [...row.children].map((item) => item.textContent)));
    // The work that is not committed has its places and no reason.
    expect(texts[0]).toEqual(['Not committed yet', 'books/']);
    expect(texts[1]).toEqual(['Members keep their books', 'The list was empty after a change of the name.', 'members/']);
    // Only documents: quiet, with no line for the reason.
    expect(texts[2]).toEqual(['docs: how to start', 'README.md']);
    await expect(rows(page).nth(2)).toHaveClass(/quiet/);
    expect(texts[3][1]).toBe('The commit gives no reason.');
    // A message is text, and the lines for programs do not show.
    expect(texts[4].slice(0, 2)).toEqual([`fix(loans): ${HOSTILE} no fine in time`, REASON]);
    expect(await page.evaluate(() => [window.__hacked, document.querySelectorAll('.card img').length])).toEqual([undefined, 0]);
  });
});

test('one commit: only its places have a mark, the way to them is bright, and the card says who says the reason', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(`${server.url}#view=change`);
    const all = await marked(page);
    await rows(page).nth(4).click();
    const own = await marked(page);
    expect(own.length).toBeLessThan(all.length);
    expect(own).toEqual(['module:library-desk::loans']);
    await expect(page.locator('#map .request.why-way')).toHaveCount(1);
    // The strengths of a selected commit stay (36a), not those of the complete change (38a).
    const near = await page.locator('#map .box.why-near:not(.marked)').evaluateAll((boxes) => boxes.map((box) => getComputedStyle(box).opacity));
    const far = await page.locator('#map .box:not(.marked, .why-near, .path-box, .open-folder)').evaluateAll((boxes) => boxes.map((box) => getComputedStyle(box).opacity));
    expect(new Set(near)).toEqual(new Set(near.length ? ['1'] : []));
    expect(new Set(far)).toEqual(new Set(['0.42']));
    await expect(card(page).locator('.why-source')).toHaveText(`From the commit message · ${AUTHOR.name}`);
    await expect(card(page).locator('.why')).toContainText(REASON);
    await expect(card(page).locator('.why')).not.toContainText('Signed-off-by');
    expect(await page.locator('body').innerText()).not.toContain('@example.com');
    await expect(card(page).locator('.to-check')).toContainText('/loans');
    await expect(card(page).locator('.where')).toContainText('src/loans/mod.rs');
    await expect(page.locator('#note')).toHaveText(`Only this change is marked: fix(loans): ${HOSTILE} no fine in time`);
    expect(await hash(page)).toBe(`#view=change&commit=${key(ids.loans)}`);
    await page.getByRole('button', { name: 'Newer', exact: true }).click();
    // A commit with no text: the page says so and names no source.
    await expect(card(page).locator('.why')).toContainText('The commit gives no reason.');
    await expect(card(page).locator('.why-source')).toHaveCount(0);
    expect(await hash(page)).toBe(`#view=change&commit=${key(ids.clock)}`);
  });
});

test('the card of a change and the list fold to one line, and the marks stay (12e, D1076)', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(`${server.url}#view=change`);
    await rows(page).nth(4).click();
    const own = await marked(page);
    await page.getByRole('button', { name: 'Fold the card' }).click();
    await expect(card(page).locator('.why')).toBeHidden();
    await expect(card(page).locator('h2')).toBeVisible();
    expect((await card(page).boundingBox()).height).toBeLessThan(48);
    expect(await marked(page)).toEqual(own);
    expect(await hash(page)).toBe(`#view=change&commit=${key(ids.loans)}`);
    await page.getByRole('button', { name: 'Show the card' }).click();
    await expect(card(page).locator('.why')).toBeVisible();
    // Escape ends the change: the list is not folded.
    await page.getByRole('button', { name: 'Fold the card' }).click();
    await page.keyboard.press('Escape');
    await expect(rows(page).first()).toBeVisible();
    // The folded list: a box shows its name there, and the end of it the list.
    await page.getByRole('button', { name: 'Fold the card' }).click();
    await expect(card(page).locator('h2')).toHaveText('5 changes');
    await page.locator('#map .boxes > .box').first().click();
    await expect(card(page).locator('.card-section').first()).toBeHidden();
    await page.keyboard.press('Escape');
    await expect(rows(page).first()).toBeVisible();
  });
});

test('a line that the picture hides shows on the way to the change', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    await page.goto(`${server.url}#view=change&commit=${key(ids.clock)}`);
    await expect(page.locator('#map .line.why-near[data-to="module:library-desk::clock"]')).toHaveCount(2);
    await expect(page.locator('#map .line.why-near[data-to="module:library-desk::clock"]').first()).toBeVisible();
    await expect(page.locator('.why-alone')).toHaveCount(0);
    await page.goto(`${server.url}#view=change&commit=${key(ids.loans)}`);
    await expect(card(page).locator('.where')).toContainText('loans/');
    await expect(page.locator('.why-alone')).toHaveCount(0);
  });
});

test('the work that is not committed has its places and says that it has no reason yet', async ({ page }) => {
  await shelf(page, async ({ server }) => {
    await page.goto(`${server.url}#view=change`);
    await rows(page).first().click();
    expect(await hash(page)).toBe('#view=change&commit=now');
    await expect(card(page).locator('.why')).toContainText('This work is not committed yet, so it has no reason yet.');
    await expect(card(page).locator('.why-source')).toHaveCount(0);
    await expect(card(page).locator('.where')).toContainText('src/books/pages.rs');
    expect(await marked(page)).toEqual(['module:library-desk::books']);
  });
  await shelf(page, async ({ server }) => {
    await page.goto(`${server.url}#view=change`);
    await expect(rows(page)).toHaveCount(4);
    await expect(rows(page).first()).toContainText('Members keep their books');
  }, { open: false });
});

test('the address keeps the commit: a new load, Back, Forward, a short hash and a commit that is not here', async ({ page }) => {
  await shelf(page, async ({ server, ids }) => {
    const heading = card(page).locator('h2');
    await page.goto(`${server.url}#view=change&commit=${key(ids.members)}`);
    await expect(heading).toHaveText('Members keep their books');
    await page.reload();
    await expect(heading).toHaveText('Members keep their books');
    await page.getByRole('button', { name: 'Older', exact: true }).click();
    await expect(heading).toHaveText('docs: how to start');
    await page.goBack();
    await expect(heading).toHaveText('Members keep their books');
    await page.goForward();
    await expect(heading).toHaveText('docs: how to start');
    // Another view leaves it out of the address, and Change has it again.
    await page.locator('[data-view=structure]').click();
    expect(await hash(page)).toBe('');
    await page.locator('[data-view=change]').click();
    await expect(heading).toHaveText('docs: how to start');
    await page.goto('about:blank');
    await page.goto(`${server.url}#view=change&commit=${ids.clock.slice(0, 7)}`);
    await expect(heading).toHaveText('Use one clock');
    expect(await hash(page)).toBe(`#view=change&commit=${key(ids.clock)}`);
    await page.goto('about:blank');
    await page.goto(`${server.url}#view=change&commit=0123456&open=nothing`);
    await expect(page.locator('#note')).toContainText('nothing');
    await page.goto('about:blank');
    await page.goto(`${server.url}#view=change&commit=0123456`);
    await expect(page.locator('#note')).toContainText('The position names a commit that is not in this list of changes: 0123456.');
    await expect(heading).toHaveText('5 changes');
    expect(await hash(page)).toBe('#view=change');
  });
});

test('the first picture does not wait for the messages', async ({ page }) => {
  await shelf(page, async ({ server }) => {
    let answer;
    await page.route('**/reasons', (route) => { answer = () => route.continue(); });
    await page.goto(`${server.url}#view=change`);
    await expect(page.locator('#map .box.marked').first()).toBeVisible();
    await expect(rows(page)).toHaveCount(0);
    await answer();
    await expect(rows(page)).toHaveCount(5);
  });
});

test('the keys: Enter on a row, the focus in the card, Escape back to the row', async ({ page }) => {
  await shelf(page, async ({ server }) => {
    await page.goto(`${server.url}#view=change`);
    await rows(page).nth(3).focus();
    await page.keyboard.press('Enter');
    await expect(page.getByRole('button', { name: 'All changes' })).toBeFocused();
    await expect(page.locator('#live')).toHaveText('Only this change is marked: Use one clock');
    await page.keyboard.press('Escape');
    await expect(rows(page)).toHaveCount(5);
    await expect(rows(page).nth(3)).toBeFocused();
    // A box has its own card in the place of the list.
    await page.locator('#map .box[data-part="module:library-desk::loans"] span.label').click();
    await expect(card(page).locator('h2')).toHaveText('loans');
    await page.keyboard.press('Escape');
    await expect(rows(page)).toHaveCount(5);
  });
});

test('no message leaves the computer: not in the page, not in a file, not in a share', async ({ page }) => {
  await shelf(page, async ({ repo, server }) => {
    const secrets = ['came back in time', 'Members keep their books', AUTHOR.name];
    const file = path.join(repo.folder, 'out.html');
    repo.run(['open', '--out', file, '--since', 'HEAD~4']);
    const served = await (await fetch(server.url)).text();
    for (const text of [fs.readFileSync(file, 'utf8'), served]) for (const secret of secrets) expect(text).not.toContain(secret);
    // Only the page has the key of the reasons.
    expect((await fetch(new URL('/reasons', server.url))).status).toBe(403);
    await page.goto(`${server.url}#view=change`);
    await expect(rows(page)).toHaveCount(5);
    await rows(page).nth(4).click();
    const sent = await page.evaluate(() => document.getElementById(document.querySelector('script[type="application/json"]').id).textContent);
    for (const secret of secrets) expect(sent).not.toContain(secret);
    // The page in a file has Change as before, and the address loses the commit.
    await page.goto(`file://${file}#view=change&commit=now`);
    await expect(page.locator('#map .box.marked').first()).toBeVisible();
    await expect(rows(page)).toHaveCount(0);
    expect(await hash(page)).toBe('#view=change');
  });
});

test('a commit in a plugin: the bright line of the request goes to the plugins', async ({ page }) => {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'why-')));
  const repo = ScratchRepo.ofExample(scratch, 'seeds', 'php-cakephp-routes', 'seeds');
  write(repo.root, PACKETS);
  repo.commitAll();
  for (const file of ['plugins/Seeds/src/Controller/PacketsController.php', 'src/Controller/GardenBedsController.php']) {
    fs.appendFileSync(path.join(repo.root, file), '\n// one\n');
    repo.git(['commit', '-q', '--no-verify', '-a', '-m', file.split('/')[0]]);
  }
  const server = await serve(repo, ['open', '--since', 'HEAD~2']);
  try {
    for (const [subject, own] of [['plugins', [false, true]], ['src', [true, false]]]) {
      await page.goto('about:blank');
      await page.goto(`${server.url}#view=change`);
      await rows(page).filter({ hasText: subject }).first().click();
      await expect(page.locator('#map .request.why-way')).toHaveCount(1);
      expect(await page.locator('#map .request').evaluateAll((all) => all.map((line) => line.matches('.why-way'))), subject).toEqual(own);
    }
  } finally {
    await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
});

test('on a phone the list of the changes folds to one line, and a box opens its card over it', async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await shelf(page, async ({ server }) => {
    await page.goto(`${server.url}#view=change`);
    await page.locator('.phone-ready').waitFor();
    await expect(rows(page)).toHaveCount(5);
    const at = () => card(page).boundingBox();
    const open = await at();
    expect([open.x, open.width, Math.round(open.y + open.height)]).toEqual([0, 390, 844]);
    // The buttons of the card are beside its words and inside the screen.
    const words = await card(page).locator('.why-hint').boundingBox();
    for (const button of await card(page).locator('.card-size').all()) {
      const own = await button.boundingBox();
      expect([own.width, own.height]).toEqual([44, 44]);
      expect(own.x + own.width).toBeLessThanOrEqual(390);
      expect(own.y + own.height).toBeLessThanOrEqual(words.y);
    }
    await page.locator('.card-fold').click();
    const line = await at();
    const size = await page.locator('#size').boundingBox();
    expect(line.height).toBeLessThan(60);
    expect(line.x + line.width).toBeLessThanOrEqual(size.x);
    // The box can be outside the screen: no finger is needed here.
    await page.locator('#map .box.m-changed:not(.open-folder)').first().dispatchEvent('click');
    await expect(card(page).locator('.card-kind')).toBeVisible();
    expect((await at()).height).toBe(open.height);
    await page.locator('.card-buttons > :last-child').click();
    // One change: its last button says what it does, and it is no `×`.
    await rows(page).last().click();
    await expect(card(page).getByRole('button', { name: 'Newer' })).toBeVisible();
    expect((await card(page).getByRole('button', { name: 'Newer' }).boundingBox()).width).toBeGreaterThan(50);
  });
});
