// The tests of the smooth start on the site (30a, "Tests", 4) against the
// local share service in Chromium, Firefox and WebKit: the order of the
// ways to install, the install script and the page for agents as text, and
// the one prompt for an agent, and no broken inline code on a phone.

const { test, expect } = require('@playwright/test');
const { service, PAGES } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;

// The ways to install, in their order (D530): the install script, then
// cargo binstall, then cargo install, which names its needs.
test('the install commands come in their order and name the version of the site', async ({ page }) => {
  await page.goto(at('/'));
  const home = await page.locator('#install .options .copy').evaluateAll((all) => all.map((b) => b.dataset.copy));
  expect(home[0]).toMatch(/^curl -fsSL https:\/\/[a-z]+\.dev\/install\.sh \| sh$/);
  expect(home[1]).toMatch(/^cargo binstall [a-z]+@\d+\.\d+\.\d+/);
  await page.goto(at('/guide/'));
  const start = await page.locator('section[aria-labelledby="install"] .copy').evaluateAll((all) => all.map((b) => b.dataset.copy));
  expect(start).toHaveLength(3);
  expect(start[0]).toBe(home[0]);
  expect(start[1]).toBe(home[1]);
  expect(start[2]).toMatch(/^cargo install [a-z]+ --locked --version \d+\.\d+\.\d+/);
  await expect(page.locator('section[aria-labelledby="install"]')).toContainText('needs Rust 1.89 or later and a C compiler');
  await expect(page.locator('section[aria-labelledby="install"] a[href="/guide/use-it-with-your-agent#prompt"]')).toHaveCount(1);
});

// The install script and the page for agents are text at the top of the
// site (D539); the script installs the version of the site (D531).
test('/install.sh and /llms.txt are text, with the version of the site', async ({ request }) => {
  const version = /data-copy="cargo install [a-z]+ --locked --version ([^"]+)"/.exec(await (await request.get(at('/guide/'))).text())[1];
  for (const path of ['/install.sh', '/llms.txt']) {
    const answer = await request.get(at(path));
    expect(answer.status(), path).toBe(200);
    expect(answer.headers()['content-type'], path).toBe('text/plain; charset=utf-8');
    expect(answer.headers()['x-content-type-options'], path).toBe('nosniff');
    const text = await answer.text();
    expect(text, path).not.toContain('{{');
    expect(text, path).toContain(version);
  }
  const script = await (await request.get(at('/install.sh'))).text();
  expect(script.startsWith('#!/bin/sh\n')).toBe(true);
  expect(script).toContain(`SITE_VERSION="${version}"`);
  const llms = await (await request.get(at('/llms.txt'))).text();
  expect(llms).toContain('/install.sh | sh');
  expect(llms).toContain('share --days 7 --json');
});

// The prompt for an agent (D538, D551): the same text on the home page and
// in the guide, shown as it is copied. It names the page for agents and the
// two commands to run, and says why not to run `map`.
test('the prompt for an agent is the same on the home page and in the guide', async ({ page }) => {
  const prompts = [];
  for (const path of ['/', '/guide/use-it-with-your-agent']) {
    await page.goto(at(path));
    await expect(page.locator('.agent-ask'), path).toHaveCount(1);
    prompts.push(await page.locator('.agent-ask .copy').getAttribute('data-copy'));
    await expect(page.locator('.agent-ask code'), path).toHaveText(prompts.at(-1));
  }
  expect(prompts[0]).toBe(prompts[1]);
  expect(prompts[0]).toMatch(/^Read https:\/\/[a-z]+\.dev\/llms\.txt\. /);
  expect(prompts[0]).toMatch(/run `[a-z]+ open` to show me the map, and `[a-z]+ share` to give me a link I can copy\./);
  expect(prompts[0]).toMatch(/Do not run `[a-z]+ map`: it writes the map into the repository\.$/);
  await expect(page.locator('#prompt')).toBeVisible();
});

// A command that breaks over two lines is hard to read and to copy.
test('no inline code breaks over two lines on a phone', async ({ page }) => {
  for (const width of [360, 390]) {
    await page.setViewportSize({ width, height: 800 });
    for (const path of PAGES) {
      await page.goto(at(path));
      const broken = await page.locator('main code').evaluateAll((all) => all
        .filter((code) => !code.closest('pre, .command, .term') && code.checkVisibility())
        .filter((code) => new Set([...code.getClientRects()].map((line) => Math.round(line.top))).size > 1)
        .map((code) => code.textContent));
      expect(broken, `${path} at ${width}`).toEqual([]);
    }
  }
});
