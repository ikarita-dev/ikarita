// Edit, Save and Commit of a description in the card (29c; D524 to D526,
// D592, D593), in Chromium, Firefox and WebKit, on a real repository with
// the hooks of the tool.

const fs = require('node:fs');
const net = require('node:net');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { NAME, BINARY, ScratchRepo } = require('../support/repo');
const { serve, stop, watch } = require('../support/serve');

test.use({ offline: false });

const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'lib/index.ts': '// Starts the shop.\n\nimport { cart } from "./cart";\nimport { pay } from "./pay";\nconsole.log(cart, pay);\n',
  'lib/cart.ts': '/**\n * @file The cart of a user. It has a limit.\n */\n\nexport const cart = () => 1;\n',
  'lib/pay.ts': 'export const pay = () => 2;\n',
};
const FILE = `docs/${NAME}/descriptions/js-app/lib.toml`;
const HOSTILE = '<img src=x onerror="window.__bad=1"> pays.\n\n[a]\nb = """';

// A repository with its map and the hooks of the tool; the tool is on the
// `PATH` of the server, so the hooks run this build.
function repository(ignore = '') {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'edit-')));
  const repo = new ScratchRepo(scratch, 'shop');
  for (const [file, text] of Object.entries(FILES)) {
    fs.mkdirSync(path.dirname(path.join(repo.root, file)), { recursive: true });
    fs.writeFileSync(path.join(repo.root, file), text);
  }
  if (ignore) fs.writeFileSync(path.join(repo.root, '.gitignore'), ignore);
  const bin = path.join(scratch, 'bin');
  fs.mkdirSync(bin);
  fs.symlinkSync(BINARY, path.join(bin, NAME));
  repo.env.PATH = `${bin}${path.delimiter}${repo.env.PATH}`;
  repo.git(['config', 'user.name', 'Ada']);
  const ci = repo.env.CI;
  delete repo.env.CI; // In CI, `map` adds no hook.
  repo.run(['map']);
  repo.env.CI = ci;
  repo.commitAll();
  return repo;
}

const card = (page) => page.locator('.card');
const open = (page, server, file) => page.goto(`${server.url}#sel=js-file:lib/${file}`);
const read = (repo) => fs.readFileSync(path.join(repo.root, FILE), 'utf8');

async function served(run, ignore) {
  const repo = repository(ignore);
  const server = await serve(repo, ['open']);
  try {
    await run(repo, server);
  } finally {
    await stop(server);
  }
}

test('Add a description: the rules, Save, the card, the box, the count and Commit', async ({ page }) => {
  await served(async (repo, server) => {
    const problems = await watch(page);
    const short = repo.git(['rev-parse', '--short=7', 'HEAD']).trim();
    await open(page, server, 'pay.ts');
    await expect(page.locator('.facts')).toContainText('1 of 3 parts has no description');
    await expect(card(page).locator('.agent-will')).toHaveText('Your agent will describe this part the next time it changes it.');
    await card(page).locator('.edit-open', { hasText: 'Add a description' }).click();
    const field = card(page).locator('.edit-field');
    const save = card(page).locator('.edit-save');
    await expect(field).toBeFocused();
    await expect(field).toHaveValue('');
    await expect(save).toBeDisabled();
    await field.fill('a'.repeat(2001));
    await expect(card(page).locator('.edit-rule')).toHaveText('Use at most 2 000 bytes.');
    await expect(save).toBeDisabled();
    await field.fill(' ');
    await expect(card(page).locator('.edit-rule')).toHaveText('Write at least one sentence.');
    await field.fill(HOSTILE);
    await field.press('ControlOrMeta+Enter');
    await expect(card(page).locator('.edit-note')).toHaveText(`✓ Saved in ${FILE}.`);
    await expect(card(page).locator('.edit-commit')).toBeFocused();
    // Text, never HTML.
    await expect(card(page).locator('.about .doc').first()).toHaveText('<img src=x onerror="window.__bad=1"> pays.');
    await expect(page.locator('.box[data-part="js-file:lib/pay.ts"] .summary')).toHaveText('<img src=x onerror="window.__bad=1"> pays.');
    await expect(page.locator('.box[data-part="js-file:lib/pay.ts"]')).toHaveClass(/selected/);
    await expect(card(page).locator('.about .age')).toHaveText(`Written by human:Ada on 2026-01-01, for commit ${short}.`);
    // No link with no remote on GitHub.
    await expect(card(page).locator('.about .age a')).toHaveCount(0);
    await expect(page.locator('.facts')).not.toContainText('no description');
    expect(read(repo)).toContain('by = "human:Ada"');
    fs.writeFileSync(path.join(repo.root, 'other.txt'), 'mine\n');
    repo.git(['add', 'other.txt']);
    await card(page).locator('.edit-commit').click();
    await expect(card(page).locator('.edit-note')).toHaveText(/^✓ Committed as [0-9a-f]{7}: docs: describe pay\.ts\.$/);
    await expect(card(page).locator('.edit-commit')).toHaveCount(0);
    const files = repo.git(['show', '--name-only', '--format=', 'HEAD']).trim().split('\n');
    expect(files).toContain(FILE);
    expect(files.every((file) => file.startsWith(`docs/${NAME}/`))).toBe(true);
    expect(files.length).toBeGreaterThan(1);
    expect(repo.git(['status', '--short'])).toBe('A  other.txt\n');
    // A reload shows the saved text.
    await page.reload();
    await expect(card(page).locator('.about .doc').first()).toContainText('pays.');
    expect(await page.evaluate(() => window.__bad)).toBeUndefined();
    expect(await problems()).toEqual([]);
  });
});

test('Edit starts from the comment, the card shows both texts, and the keys', async ({ page }) => {
  await served(async (repo, server) => {
    await open(page, server, 'cart.ts');
    await card(page).locator('.edit-open', { hasText: 'Edit' }).click();
    const field = card(page).locator('.edit-field');
    await expect(field).toHaveValue('The cart of a user.');
    // Escape cancels only when the text did not change.
    await field.fill('Keeps what a user buys.');
    await field.press('Escape');
    await expect(field).toBeVisible();
    // A draft stays when the person looks at another part.
    await page.locator('.box[data-part="js-file:lib/pay.ts"]').click();
    await expect(field).toHaveCount(0);
    await page.locator('.box[data-part="js-file:lib/cart.ts"]').click();
    await expect(field).toHaveValue('Keeps what a user buys.');
    await field.fill('The cart of a user.');
    await field.press('Escape');
    await expect(card(page).locator('.edit-open')).toBeFocused();
    await expect(card(page)).toBeVisible();
    await card(page).locator('.edit-open').click();
    await field.fill('Keeps what a user buys.');
    await card(page).locator('.card-button', { hasText: 'Cancel' }).click();
    await expect(card(page).locator('.about .doc')).toContainText('The cart of a user.');
    await card(page).locator('.edit-open').click();
    await field.fill('Keeps what a user buys.');
    await card(page).locator('.edit-save').click();
    await expect(card(page).locator('.text-from')).toHaveText(['From the description file', 'From the doc comment']);
    expect(fs.readFileSync(path.join(repo.root, 'lib/cart.ts'), 'utf8')).toBe(FILES['lib/cart.ts']);
    // The code changes: a quiet line, at the next start.
    fs.appendFileSync(path.join(repo.root, 'lib/cart.ts'), 'export const more = 2;\n');
    const again = await serve(repo, ['open']);
    try {
      await open(page, again, 'cart.ts');
      await expect(card(page).locator('.about .age').first()).toHaveText(/^Written by human:Ada on 2026-01-01, for commit [0-9a-f]{7}\. The code changed after this text\.$/);
    } finally {
      await stop(again);
    }
  });
});

test('a file that changed is never written over, and a commit that git refuses says why', async ({ page }) => {
  await served(async (repo, server) => {
    await open(page, server, 'pay.ts');
    await card(page).locator('.edit-open').click();
    const field = card(page).locator('.edit-field');
    await field.fill('Mine.');
    repo.run(['describe', 'lib/pay.ts', 'Of an agent.', '--by', 'tool/model']);
    await card(page).locator('.edit-save').click();
    const failed = card(page).locator('.edit-note.failed');
    await expect(failed).toHaveText('Someone changed this description file after the page loaded (for example an agent). Your text is not saved. Copy it, then reload the page.');
    await expect(field).toHaveValue('Mine.');
    await field.fill('Mine, again.');
    await expect(card(page).locator('.edit-save')).toBeDisabled();
    expect(read(repo)).toContain('Of an agent.');
    await page.reload();
    await expect(card(page).locator('.about .doc')).toHaveText('Of an agent.');
    await card(page).locator('.edit-open').click();
    await field.fill('Mine.');
    await card(page).locator('.edit-save').click();
    const merge = path.join(repo.root, '.git', 'MERGE_HEAD');
    fs.writeFileSync(merge, repo.git(['rev-parse', 'HEAD']));
    await card(page).locator('.edit-commit').click();
    await expect(failed).toHaveText('A merge is in progress. Commit the description file with the merge.');
    fs.rmSync(merge);
    fs.writeFileSync(path.join(repo.root, '.git', 'hooks', 'commit-msg'), '#!/bin/sh\necho "no ticket" >&2\nexit 1\n', { mode: 0o755 });
    await card(page).locator('.edit-commit').click();
    await expect(failed).toHaveText('A git hook stopped the commit:');
    await expect(card(page).locator('.edit pre')).toContainText('no ticket');
    await expect(card(page).locator('.edit-commit')).toBeEnabled();
  });
});

test('when the server stopped, Save says so and the field keeps the text', async ({ page }) => {
  const repo = repository();
  const server = await serve(repo, ['open']);
  await open(page, server, 'pay.ts');
  await card(page).locator('.edit-open').click();
  await card(page).locator('.edit-field').fill('Pays.');
  await stop(server);
  const hold = net.createServer((socket) => socket.destroy());
  await new Promise((resolve) => hold.listen(Number(new URL(server.url).port), '127.0.0.1', resolve));
  await card(page).locator('.edit-save').click();
  await expect(card(page).locator('.edit-note.failed')).toHaveText(`The map server stopped. Run ${NAME} open again to save.`);
  await expect(card(page).locator('.edit-field')).toHaveValue('Pays.');
  await expect(card(page).locator('.edit-save')).toBeEnabled();
  hold.close();
});

test('a page in a file shows the texts and has no Edit', async ({ page }) => {
  const repo = repository();
  repo.run(['describe', 'lib/cart.ts', 'Keeps what a user buys.', '--by', 'tool/model']);
  const file = path.join(repo.folder, 'page.html');
  repo.run(['open', '--out', file]);
  await page.goto(`file://${file}#sel=js-file:lib/cart.ts`);
  await expect(card(page).locator('.text-from')).toHaveCount(2);
  await expect(card(page).locator('.about .age').first()).toHaveText(/^Written by tool\/model on 2026-01-01, for commit [0-9a-f]{7}\.$/);
  await expect(page.locator('.edit, .edit-open')).toHaveCount(0);
  expect(fs.readFileSync(file, 'utf8')).not.toContain('sha256:');
});

test('a file that git ignores has Save, a quiet line that says why, and no Commit', async ({ page }) => {
  await served(async (repo, server) => {
    await open(page, server, 'pay.ts');
    await card(page).locator('.edit-open').click();
    await card(page).locator('.edit-field').fill('Only here.');
    await card(page).locator('.edit-save').click();
    await expect(card(page).locator('.edit-note')).toHaveText(`✓ Saved in ${FILE}.`);
    await expect(card(page).locator('.edit-say')).toHaveText('git ignores this file, so there is nothing to commit. The text is only on this computer.');
    await expect(card(page).locator('.edit-commit')).toHaveCount(0);
    await expect(card(page).locator('.edit-open')).toBeFocused();
    expect(repo.git(['status', '--short'])).toBe('');
    await page.reload();
    await expect(card(page).locator('.about .doc')).toHaveText('Only here.');
  }, `docs/${NAME}/descriptions/\n`);
});

test('Share of a served page has the saved text and not the name of the person (D596)', async ({ page, context }) => {
  const service = JSON.parse(process.env.PAGE_TESTS_SERVICE).origin;
  const repo = repository();
  const server = await serve(repo, ['open', '--service', service]);
  try {
    await page.addInitScript(() => {
      const board = { writeText: (text) => { window.__copied = text; return Promise.resolve(); } };
      Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => board });
      // What the page encodes before the lock is the snapshot that it sends.
      const { encode } = TextEncoder.prototype;
      TextEncoder.prototype.encode = function (text) {
        if (String(text).startsWith('{"snapshot"')) window.__sent = text;
        return encode.call(this, text);
      };
    });
    await open(page, server, 'pay.ts');
    await card(page).locator('.edit-open').click();
    await card(page).locator('.edit-field').fill('Pays an order.');
    await card(page).locator('.edit-save').click();
    await expect(card(page).locator('.about .age')).toContainText('Written by human:Ada on');
    await page.locator('#share').click();
    await expect(page.locator('#tip')).toContainText('Link copied.');
    const sent = await page.evaluate(() => window.__sent);
    expect(sent).toContain('"text":"Pays an order."');
    expect(sent).toContain('"by":"a person"');
    expect(sent).not.toContain('Ada');
    expect(sent).not.toContain('descriptions/');
    expect(sent).toMatch(/"descriptionFiles":null,"served":false\}\n$/);
    const shared = await context.newPage();
    await shared.goto(await page.evaluate(() => window.__copied));
    await expect(card(shared).locator('.about .age')).toContainText('Written by a person on 2026-01-01');
    await expect(shared.locator('.edit-open')).toHaveCount(0);
  } finally {
    await stop(server);
  }
});

test('the commit is a link when the places in the code are links', async ({ page }) => {
  const repo = repository();
  repo.run(['describe', 'lib/pay.ts', 'Pays.', '--by', 'tool/model']);
  repo.commitAll();
  const commit = repo.git(['rev-parse', 'HEAD~1']).trim();
  repo.git(['remote', 'add', 'origin', 'git@github.com:example-org/shop.git']);
  repo.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
  const file = path.join(repo.folder, 'page.html');
  repo.run(['open', '--out', file]);
  await page.goto(`file://${file}#sel=js-file:lib/pay.ts`);
  const link = card(page).locator('.about .age a');
  await expect(link).toHaveText(commit.slice(0, 7));
  await expect(link).toHaveAttribute('href', `https://github.com/example-org/shop/commit/${commit}`);
  await expect(link).toHaveAttribute('rel', 'noopener noreferrer');
});

for (const [width, height] of [[390, 844], [1440, 900], [1920, 1080], [2560, 1440]]) {
  for (const ground of ['ink', 'paper']) {
    test(`the field and its buttons fit the card at ${width} px on ${ground}`, async ({ page }) => {
      await served(async (repo, server) => {
        await page.setViewportSize({ width, height });
        await open(page, server, 'cart.ts');
        await page.locator(`#ground [data-ground="${ground}"]`).click();
        await card(page).locator('.edit-open').click();
        const field = card(page).locator('.edit-field');
        await field.fill('A line of the text.\n'.repeat(30));
        expect(Number(await field.getAttribute('rows'))).toBe(12);
        const body = await card(page).locator('.card-body').evaluate((node) => ({ wide: node.scrollWidth, room: node.clientWidth }));
        expect(body.wide).toBeLessThanOrEqual(body.room);
        const [a, b] = await Promise.all([field.boundingBox(), card(page).locator('.edit-buttons').boundingBox()]);
        expect(b.y).toBeGreaterThanOrEqual(a.y + a.height);
      });
    });
  }
}
