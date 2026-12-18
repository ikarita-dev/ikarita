// The template view (23a, 23b; D347 to D360, D391, D392), in Chromium,
// Firefox and WebKit: `template` and `open` in a terminal serve the page
// from 127.0.0.1 with the view next to it; each pick changes the preview
// on the top of the real file; Custom checks its rules; Save writes the
// settings file; a stopped server is named; after a template nothing is
// orange. A page with no server has no view and no button.

const fs = require('node:fs');
const net = require('node:net');
const os = require('node:os');
const path = require('node:path');
const { spawn } = require('node:child_process');
const { test, expect } = require('@playwright/test');
const { NAME, BINARY, ScratchRepo } = require('../support/repo');

// The page talks to its server on 127.0.0.1.
test.use({ offline: false });

const FILES = {
  'package.json': '{ "name": "shop" }\n',
  'lib/index.ts': 'import { orders } from "./orders";\nimport { cart } from "./cart";\nconsole.log(orders, cart);\n',
  'lib/session.ts': 'import { auth } from "./auth";\n\nexport const session = () => auth.verify("token");\n',
  'lib/auth.ts': 'export const auth = { verify: (token: string) => token.length > 0 };\n',
  'lib/orders.ts': '/**\n * @file The orders of a user.\n */\nimport { session } from "./session";\n\nexport const orders = () => session();\n',
  'lib/cart.ts': 'import { session } from "./session";\n\nexport const cart = () => session();\n',
};

// A new repository with the files; `settings` is the text of the settings
// file, or none.
function repository(settings = null) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'template-')));
  const repo = new ScratchRepo(scratch, 'shop');
  for (const [file, text] of Object.entries(FILES)) {
    fs.mkdirSync(path.dirname(path.join(repo.root, file)), { recursive: true });
    fs.writeFileSync(path.join(repo.root, file), text);
  }
  if (settings) fs.writeFileSync(path.join(repo.root, `${NAME}.toml`), settings);
  repo.commitAll();
  return repo;
}

// The command in a terminal: the server and its address.
function serve(repo, args) {
  const child = spawn(BINARY, args, {
    cwd: repo.root, env: { ...repo.env, [`${NAME.toUpperCase()}_TEST_TERMINAL`]: '1' }, stdio: ['ignore', 'pipe', 'pipe'],
  });
  return new Promise((resolve, reject) => {
    let text = '';
    child.stdout.on('data', (chunk) => {
      text += chunk;
      const found = /(http:\/\/127\.0\.0\.1:\d+\/\S*)\n/.exec(text);
      if (found) resolve({ child, url: found[1] });
    });
    child.on('exit', (code) => reject(new Error(`the server stopped (${code}): ${text}`)));
  });
}

const stop = (server) => new Promise((resolve) => {
  server.child.removeAllListeners('exit');
  server.child.on('exit', resolve);
  server.child.kill('SIGTERM');
});

// Each error of the script and each violation of the content policy.
async function watch(page) {
  const problems = [];
  page.on('pageerror', (error) => problems.push(error.message));
  await page.addInitScript(() => document.addEventListener('securitypolicyviolation', (event) => {
    window.__violations = (window.__violations || []).concat(event.violatedDirective);
  }));
  return async () => problems.concat(await page.evaluate(() => window.__violations || []).catch(() => []));
}

const card = (page) => page.locator('.card');
const topLines = (page) => page.locator('.tpl-top').innerText();
const pick = (page, words) => page.locator('.tpl-row', { hasText: words }).locator('input').check();

test('template opens the view on the proposed part, with the top of its real file', async ({ page }) => {
  const repo = repository();
  const server = await serve(repo, ['template']);
  try {
    const problems = await watch(page);
    expect(server.url).toMatch(/\/\?template$/);
    await page.goto(server.url);
    await expect(page.locator('.tpl h2')).toHaveText('Choose a description template');
    await expect(page.locator('.tpl-say')).toHaveText('Agents will add this comment at the top of each file they change.');
    await expect(page.locator('.tpl-row b')).toHaveText(['Doc comment', 'Plain comment', 'Custom']);
    await expect(card(page).locator('.card-label')).toHaveText('session.ts');
    await expect(page.locator('#map')).toHaveCSS('visibility', 'hidden');
    await expect(page.locator('.tpl-save')).toBeDisabled();
    expect(await topLines(page)).toContain('import { auth } from "./auth";');
    expect(await problems()).toEqual([]);
  } finally {
    await stop(server);
  }
});

test('each pick changes the preview, and Custom names the first rule that its text breaks', async ({ page }) => {
  const repo = repository();
  const server = await serve(repo, ['template']);
  try {
    await page.goto(server.url);
    await pick(page, 'Doc comment');
    await expect(page.locator('.about > .tpl-chip')).toHaveText('Preview: Doc comment');
    await expect(page.locator('.tpl-add').first()).toHaveText('+1/**');
    expect(await topLines(page)).toContain(' * @file What this file does, in one');
    await pick(page, 'Plain comment');
    expect(await topLines(page)).toContain('// What this file does, in one');
    await pick(page, 'Custom');
    const field = page.locator('.tpl-field');
    await field.fill('// Team: web\n// Summary: {description}');
    expect(await topLines(page)).toContain('// Summary: What this file does, in one');
    await expect(page.locator('.tpl-save')).toBeEnabled();
    for (const [text, rule] of [
      ['// Summary', 'Write {description} exactly one time.'],
      ['Summary: {description}', 'Write a comment: start with /* and end with */, or start each line with //.'],
      [`// {description}${'\n//'.repeat(12)}`, 'Use at most 12 lines and 600 bytes.'],
      ['/**\n * @see x\n * {description}\n */', 'Put {description} before each line that starts with @.'],
    ]) {
      await field.fill(text);
      await expect(page.locator('.tpl-rule')).toHaveText(rule);
      await expect(page.locator('.tpl-save')).toBeDisabled();
    }
  } finally {
    await stop(server);
  }
});

test('Save writes the settings file; then nothing is orange, the bar has the chip, and a reload keeps it', async ({ page }) => {
  const repo = repository();
  const server = await serve(repo, ['template']);
  try {
    await page.goto(server.url);
    await expect(page.locator('.tpl-flag')).toHaveText('! No template');
    const orange = await page.locator('.facts .earth').evaluate((node) => getComputedStyle(node).color);
    await pick(page, 'Doc comment');
    await page.locator('.tpl-save').click();
    await expect(page.locator('.tpl-note')).toHaveText(`✓ Saved in ${NAME}.toml. Commit it with your next change.`);
    expect(fs.readFileSync(path.join(repo.root, `${NAME}.toml`), 'utf8')).toContain('template = "doc"');
    const chip = page.locator('.facts .tpl-chip');
    await expect(chip).toHaveText('✓ Doc comment');
    await expect(chip).toHaveAttribute('title', 'Description template: Doc comment. Click to change it.');
    await expect(page.locator('.tpl-flag')).toHaveCount(0);
    expect(await page.locator('.facts .earth').evaluate((node) => getComputedStyle(node).color)).not.toBe(orange);
    await page.locator('.tpl-close').click();
    await expect(card(page).locator('.agent-will')).toHaveText('Your agent will add the description, using your template, the next time it changes this file.');
    await expect(card(page).locator('.tpl-choose')).toHaveCount(0);
    await page.reload();
    await expect(page.locator('.tpl-row', { hasText: 'Doc comment' }).locator('input')).toBeChecked();
    await expect(page.locator('.tpl-save')).toBeDisabled();
  } finally {
    await stop(server);
  }
});

test('the card button opens the view on its own part, the bar button on the proposed part', async ({ page }) => {
  const repo = repository();
  const server = await serve(repo, ['open']);
  try {
    await page.goto(`${server.url}#open=js-app:lib&sel=js-file:lib/auth.ts`);
    await expect(card(page).locator('.no-description')).toHaveText('No description in the code.');
    await card(page).locator('.tpl-choose').click();
    await expect(page.locator('.tpl')).toBeVisible();
    await expect(card(page).locator('.card-label')).toHaveText('auth.ts');
    await expect(card(page).locator('.tpl-choose')).toHaveCount(0);
    await page.locator('.tpl-close').click();
    await expect(page.locator('#map')).toHaveCSS('visibility', 'visible');
    await page.locator('.tpl-flag').click();
    await expect(card(page).locator('.card-label')).toHaveText('session.ts');
  } finally {
    await stop(server);
  }
});

test('when the server stopped, Save says so and the preview keeps the added lines', async ({ page }) => {
  const repo = repository();
  const server = await serve(repo, ['template']);
  await page.goto(server.url);
  await expect(page.locator('.tpl-top')).toBeVisible();
  await stop(server);
  // The port stays closed: a server of another test cannot take it.
  const hold = net.createServer((socket) => socket.destroy());
  await new Promise((resolve) => hold.listen(Number(new URL(server.url).port), '127.0.0.1', resolve));
  await pick(page, 'Plain comment');
  await page.locator('.tpl-save').click();
  await expect(page.locator('.tpl-note.failed')).toHaveText(`The map server stopped. Run ${NAME} template again to save.`);
  await expect(page.locator('.tpl-save')).toBeVisible();
  await expect(page.locator('.tpl-add').first()).toContainText('// What this file does');
  hold.close();
});

test('a page with no server has no view and no button: the words before and after a template', async ({ page }) => {
  for (const [settings, after] of [[null, false], ['[descriptions]\ntemplate = "plain"\n', true]]) {
    const repo = repository(settings);
    const file = path.join(repo.folder, 'page.html');
    repo.run(['open', '--out', file]);
    await page.goto(`file://${file}#open=js-app:lib&sel=js-file:lib/auth.ts`);
    await expect(card(page).locator('.no-description')).toHaveText('No description in the code.');
    await expect(page.locator('.tpl-flag, .tpl-chip, .tpl-choose, .tpl')).toHaveCount(0);
    await expect(card(page).locator('.agent-will')).toHaveCount(after ? 1 : 0);
    const style = await card(page).locator('.no-description').evaluate((node) => getComputedStyle(node).fontStyle);
    expect(style).toBe(after ? 'normal' : 'italic');
  }
});

for (const [width, height] of [[390, 844], [1440, 900], [1920, 1080], [2560, 1440]]) {
  for (const ground of ['ink', 'paper']) {
    test(`the section sits next to the card at ${width} px on ${ground} (D359)`, async ({ page }) => {
      const repo = repository();
      const server = await serve(repo, ['template']);
      try {
        await page.setViewportSize({ width, height });
        await page.goto(server.url);
        await page.locator(`#ground [data-ground="${ground}"]`).click();
        await pick(page, 'Doc comment');
        const section = await page.locator('.tpl').boundingBox();
        const box = await card(page).boundingBox();
        if (width < 700) {
          expect(Math.abs(section.x - box.x)).toBeLessThan(1);
          expect(section.y + section.height).toBeLessThanOrEqual(box.y);
        } else {
          expect(Math.round(box.x - (section.x + section.width))).toBe(10);
          expect(section.y).toBe(box.y);
        }
      } finally {
        await stop(server);
      }
    });
  }
}

test('Share of a served page goes through its server to the share service (D349)', async ({ page }) => {
  const service = JSON.parse(process.env.PAGE_TESTS_SERVICE).origin;
  const repo = repository();
  const server = await serve(repo, ['open', '--service', service]);
  try {
    const problems = await watch(page);
    await page.addInitScript(() => {
      const board = { writeText: (text) => { window.__copied = text; return Promise.resolve(); } };
      Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => board });
    });
    const requests = [];
    page.on('request', (request) => requests.push(`${request.method()} ${request.url()}`));
    await page.goto(server.url);
    await page.locator('#share').click();
    await expect(page.locator('#tip')).toContainText('Link copied.');
    const origin = new URL(server.url).origin;
    expect(requests).toContain(`POST ${origin}/share`);
    expect(requests.filter((request) => request.includes(service))).toEqual([]);
    expect(await page.evaluate(() => window.__copied)).toMatch(new RegExp(`^${service}/s/[A-Za-z0-9_-]{22}#k=`));
    expect(await problems()).toEqual([]);
  } finally {
    await stop(server);
  }
});
