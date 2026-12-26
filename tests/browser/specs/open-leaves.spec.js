// The map that an agent opens (23c), in Chromium, Firefox and WebKit: it has
// the list of the changes after the command returned, and each place that
// needs the server says it when the server stopped.

const { execFileSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { pathToFileURL } = require('node:url');
const { test, expect } = require('../support/test');
const { NAME, BINARY, ScratchRepo } = require('../support/repo');
const { openForAgent, watch } = require('../support/serve');

test.use({ offline: false, viewport: { width: 1440, height: 900 } });

const REASON = 'A reader got a fine for a book that came back in time.';
const NO_LIST = `This page has no list of commits. Run ${NAME} open in a terminal to see it.`;
const rows = (page) => page.locator('.why-row');
const card = (page) => page.locator('.card');

// A small Rust app with one commit after the compared point.
async function library(page, run) {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'leaves-')));
  const repo = ScratchRepo.ofExample(scratch, 'desk', 'rust-request-library', 'desk');
  fs.appendFileSync(path.join(repo.root, 'src/loans/mod.rs'), '// one\n');
  repo.git(['commit', '-q', '-a', '--no-verify', '-m', 'fix(loans): no fine in time', '-m', REASON]);
  const problems = await watch(page);
  await page.goto('about:blank');
  try {
    await run(repo);
    expect(await problems()).toEqual([]);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
}

async function opened(repo, run) {
  const agent = openForAgent(repo, ['--since', 'HEAD~1']);
  try {
    await run(agent);
  } finally {
    await agent.end();
  }
}

test('the map of an agent has the list, and continues when its server stopped', async ({ page }) => {
  await library(page, (repo) => opened(repo, async ({ result, end }) => {
    await page.goto(`${result.address}#view=change`);
    await expect(rows(page)).toHaveCount(1);
    await expect(rows(page)).toContainText(REASON);
    await expect(page.locator('#note')).not.toContainText(NO_LIST);
    // The person reads the list for a long time, then selects the change.
    await page.route('**/differs/**', (route) => route.abort('connectionrefused'));
    await end();
    await rows(page).click();
    await expect(card(page).locator('.why')).toContainText(REASON);
    await expect(card(page)).toContainText(`The map server stopped. Run ${NAME} open again to see what is different.`);
    // All that is in the page works.
    await page.locator('#map .box').first().click();
    await expect(card(page).locator('h2')).toBeVisible();
  }));
});

test('a list that does not come says why', async ({ page }) => {
  await library(page, (repo) => opened(repo, async ({ result }) => {
    await page.route('**/reasons', (route) => route.abort('connectionrefused'));
    await page.goto(`${result.address}#view=change`);
    await expect(card(page)).toHaveText(`The map server stopped. Run ${NAME} open again to see the changes.`);
    await expect(page.locator('#map .box.marked').first()).toBeVisible();
  }));
});

test('after a new open, the page of before says to reload', async ({ page }) => {
  await library(page, (repo) => opened(repo, async (before) => {
    await page.goto(`${before.result.address}#view=change`);
    await expect(rows(page)).toHaveCount(1);
    await opened(repo, async (after) => {
      expect(after.result.address).toBe(before.result.address);
      await rows(page).click();
      await expect(card(page)).toContainText('The map server started again. Reload the page to see what is different.');
      await page.reload();
      await expect(card(page)).not.toContainText('Reload the page');
      await expect(card(page).locator('.why')).toContainText(REASON);
    });
  }));
});

test('the page in a file says that it has no list', async ({ page }) => {
  await library(page, async (repo) => {
    const text = execFileSync(BINARY, ['open', '--json', '--since', 'HEAD~1'], { cwd: repo.root, env: repo.env, encoding: 'utf8' });
    const { address, page: file } = JSON.parse(text).open;
    expect(address).toBeNull();
    await page.goto(`${pathToFileURL(file)}#view=change`);
    await expect(page.locator('#note')).toContainText(NO_LIST);
    await page.goto(`${pathToFileURL(file)}#view=structure`);
    await expect(page.locator('#note')).not.toContainText(NO_LIST);
  });
});
