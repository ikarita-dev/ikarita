// A manifest that is broken in one commit and repaired in the next (D1013), in
// Chromium, Firefox and WebKit, with the local server: no view and no card says
// that its parts, addresses or tables are gone or new.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { NAME, ScratchRepo } = require('../support/repo');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

// A small app; one commit breaks `file` and the next one repairs it. The page
// is the one of the broken commit, or of the repaired one.
async function shelf(page, file, { repaired, since }, run) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'unread-')));
  const repo = ScratchRepo.ofExample(scratch, 'desk', 'rust-request-library', 'desk');
  const at = path.join(repo.root, file);
  const good = fs.readFileSync(at, 'utf8');
  // Each commit also changes code: a card of only manifests has no addresses.
  const commit = (subject) => {
    fs.appendFileSync(path.join(repo.root, 'src/loans/mod.rs'), `// ${subject}\n`);
    repo.git(['add', '-A']);
    repo.git(['commit', '-q', '--no-verify', '-m', subject]);
    return repo.git(['rev-parse', 'HEAD']).trim();
  };
  const ids = {};
  fs.writeFileSync(at, `[package\n${good}`);
  ids.broken = commit('Break it');
  if (repaired) {
    fs.writeFileSync(at, good);
    ids.repaired = commit('Repair it');
  }
  const server = await serve(repo, ['open', '--since', since]);
  const problems = await watch(page);
  await page.goto('about:blank');
  try {
    await run({ server, ids });
    expect(await problems()).toEqual([]);
  } finally {
    if (server.child.exitCode === null && server.child.signalCode === null) await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

const card = (page) => page.locator('.card');
const note = (page) => page.locator('#note .notice');
const marks = (page) => page.locator('#map .box.m-new, #map .box.m-removed, #map .line.m-new, #map .line.m-removed');
const commitAt = (server, id) => `${server.url}#view=change&commit=${id.slice(0, 10)}`;

for (const file of ['crates/ledger/Cargo.toml', 'Cargo.toml']) {
  test(`${file} is broken now: the map says what it cannot know`, async ({ page }) => {
    await shelf(page, file, { repaired: false, since: 'HEAD~1' }, async ({ server, ids }) => {
      await page.goto(server.url);
      await expect(note(page)).toHaveText(`${NAME} cannot read ${file}:1, so its parts are not on the map.`);
      await page.goto(`${server.url}#view=impact`);
      await expect(note(page)).toHaveText(`${NAME} cannot read ${file}:1, so the map does not know what its parts use.`);
      await page.goto(`${server.url}#view=change`);
      await expect(note(page)).toHaveText(`${NAME} cannot read ${file}:1, so the map does not know what changed there.`);
      await expect(marks(page)).toHaveCount(0);
      await expect(page.locator('#map .box.m-changed', { hasText: 'PostgreSQL' })).toHaveCount(0);
      await page.goto(commitAt(server, ids.broken));
      await expect(card(page)).toContainText('Break it');
      await expect(card(page).locator('.differs-lost, .differs-new')).toHaveCount(0);
    });
  });

  test(`${file} was broken before: the repair makes nothing new`, async ({ page }) => {
    await shelf(page, file, { repaired: true, since: 'HEAD~1' }, async ({ server, ids }) => {
      await page.goto(`${server.url}#view=change`);
      await expect(note(page)).toHaveText(`${NAME} could not read ${file}:1 at ${ids.broken.slice(0, 7)}, so the map does not know what changed there.`);
      await expect(marks(page)).toHaveCount(0);
      await page.goto(server.url);
      await expect(note(page)).toHaveCount(0);
    });
  });
}

test('the card of each of the two changes says why it does not know the difference', async ({ page }) => {
  await shelf(page, 'Cargo.toml', { repaired: true, since: 'HEAD~2' }, async ({ server, ids }) => {
    for (const [id, words] of [[ids.broken, 'after'], [ids.repaired, 'before']]) {
      await page.goto(commitAt(server, id));
      await expect(card(page).locator('.differs-unread')).toHaveText(`${NAME} could not read Cargo.toml:1 ${words} this change. So it does not know all differences here.`);
      await expect(card(page).locator('.differs-lost, .differs-new')).toHaveCount(0);
      await expect(card(page)).not.toContainText('no longer');
    }
  });
});
