// The tests of the smooth start on the site (30a, "Tests", 4) against the
// local share service in Chromium, Firefox and WebKit: the order of the
// ways to install, the install script and the page for agents as text, and
// no broken inline code on a phone. The way with an agent is in
// site-agent.spec.js.

const { test, expect } = require('../support/test');
const { service, PAGES } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;

// The ways to install, in their order (D530): the install script, then
// cargo install, which names its needs, then cargo binstall, which is an
// extra tool of cargo and so is not on the home page (D711).
test('the install commands come in their order and name the version of the site', async ({ page }) => {
  await page.goto(at('/'));
  const home = await page.locator('#install .options .copy').evaluateAll((all) => all.map((b) => b.dataset.copy));
  expect(home[0]).toMatch(/^curl -fsSL https:\/\/[a-z]+\.dev\/install\.sh \| sh$/);
  expect(home).toHaveLength(2);
  expect(home[1]).toMatch(/^cargo install [a-z]+ --locked --version \d+\.\d+\.\d+/);
  await expect(page.locator('#install')).toContainText('needs Rust 1.89 or later and a C compiler');
  await expect(page.locator('body')).not.toContainText('binstall');
  await page.goto(at('/guide/install-and-set-up'));
  const start = await page.locator('section[aria-labelledby="install"] .copy').evaluateAll((all) => all.map((b) => b.dataset.copy));
  expect(start).toHaveLength(3);
  expect(start[0]).toBe(home[0]);
  expect(start[1]).toBe(home[1]);
  expect(start[2]).toMatch(/^cargo binstall [a-z]+@\d+\.\d+\.\d+/);
  await expect(page.locator('section[aria-labelledby="install"]')).toContainText('an extra tool of cargo');
  await expect(page.locator('section[aria-labelledby="install"]')).toContainText('needs Rust 1.89 or later and a C compiler');
});

// The install script and the page for agents are text at the top of the
// site (D539); the script installs the version of the site (D531).
test('/install.sh and /llms.txt are text, with the version of the site', async ({ request }) => {
  const version = /data-copy="cargo install [a-z]+ --locked --version ([^"]+)"/.exec(await (await request.get(at('/guide/install-and-set-up'))).text())[1];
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

// A long command breaks only between its parts, and the sign $ is never
// alone on its line.
test('a command to copy breaks only between its parts', async ({ page }) => {
  for (const width of [360, 390, 768, 1024, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    for (const path of ['/', '/guide/']) {
      await page.goto(at(path === '/guide/' ? '/guide/#terminal' : path));
      const bad = await page.locator('.command:not(.ask) code:has(.nw)').evaluateAll((all) => all.filter((code) => {
        const box = code.getBoundingClientRect();
        const parts = [...code.querySelectorAll('.nw')].map((part) => part.getClientRects());
        const first = parts[0][0];
        return parts.some((lines) => lines.length > 1 || lines[0].right > box.right)
          || first.left < box.left + Number.parseFloat(getComputedStyle(code).paddingLeft) + 5
          || first.top > box.top + 30;
      }).map((code) => code.textContent));
      expect(bad, `${path} at ${width}`).toEqual([]);
    }
  }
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
