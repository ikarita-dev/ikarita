// The way with an agent on the site (30b, "Tests") against the local share
// service in Chromium, Firefox and WebKit: the line to paste on each page,
// its place before the way by hand, the size of its Copy button, the
// runbook as text, and the ways for a robot to find the pages for agents.

const { test, expect } = require('../support/test');
const { service, PAGES, MOVED, GUIDE } = require('../support/site');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;
const LINE = /^Read https:\/\/[a-z]+\.dev\/setup\.md and follow it\.$/;
const PROMISE = 'Nothing is installed or changed until you say yes.';

test('the line for an agent is the same in each place, and is shown as it is copied', async ({ page }) => {
  for (const [path, count] of [['/', 1], ['/guide/', 1], ['/guide/use-it-with-your-agent', 1]]) {
    await page.goto(at(path));
    const lines = page.locator('.agent-ask');
    await expect(lines, path).toHaveCount(count);
    for (const line of await lines.all()) {
      const copied = await line.locator('.copy').getAttribute('data-copy');
      expect(copied, path).toMatch(LINE);
      await expect(line.locator('code'), path).toHaveText(copied);
    }
  }
});

test('the hero has no button, and Install starts with the way with the agent', async ({ page }) => {
  await page.goto(at('/'));
  await expect(page.locator('.hero').locator('a, button')).toHaveCount(0);
  const install = page.locator('#install');
  expect(await install.locator('h3').allTextContents()).toEqual(['With your agent', 'In your terminal']);
  await expect(install.locator('.agent-steps li')).toHaveCount(4);
  await expect(install.locator('.agent-ask + .agent-promise')).toHaveText(PROMISE);
  const never = install.locator('.agent-never');
  for (const words of ['No sudo', 'no password', 'no change in your code', 'unless you ask for a link']) await expect(never).toContainText(words);
  // The green button of the bar goes to the line to copy: a visitor sees it with no
  // more scroll, and it is as high as a button.
  await page.locator('.bar').getByRole('link', { name: 'Install' }).click();
  await expect(install.locator('.agent-promise')).toBeInViewport({ ratio: 1 });
  const line = await install.locator('.agent-ask').boundingBox();
  expect(line.height).toBeLessThanOrEqual(46);
  const top = async (selector) => (await install.locator(selector).first().boundingBox()).y;
  expect(await top('.platforms')).toBeLessThan(line.y);
  expect(line.y).toBeLessThan(await top('.agent-steps'));
  expect(await top('.agent-read')).toBeLessThan(await top('#by-hand'));
  // GitHub is no button of the hero: the footer has it on each width (D691).
  await page.setViewportSize({ width: 390, height: 800 });
  await expect(page.locator('footer').getByRole('link', { name: 'GitHub' })).toBeVisible();
});

// The install by an agent is not a need of the tool: the same two sentences
// are in each place (30b, "The words about an LLM").
test('the site says in each place that the tool itself uses no LLM', async ({ page, request }) => {
  const words = /^[a-z]+ itself uses no LLM\. It reads your code and draws the map\./m;
  for (const path of ['/', '/guide/']) {
    await page.goto(at(path));
    await expect(page.locator('.no-llm'), path).toHaveText(words);
  }
  for (const path of ['/llms.txt', '/setup.md']) expect(await (await request.get(at(path))).text(), path).toMatch(words);
});

test('Start and the home page say the same about the way with the agent', async ({ page }) => {
  const words = {};
  for (const path of ['/', '/guide/']) {
    await page.goto(at(path));
    const way = page.locator(path === '/' ? '.agent-way' : '#agent');
    words[path] = [await way.locator('.agent-steps').innerText(), await way.locator('.agent-promise').innerText(), await way.locator('p').first().innerText()];
  }
  expect(words['/guide/']).toEqual(words['/']);
  expect(await page.locator('main h2').allTextContents()).toEqual(['Install', 'Your map', 'Understand one change', 'What works for your framework']);
  await page.goto(at('/docs/agents'));
  await expect(page.locator('#list + pre')).toContainText('I INSTALL WHEN YOU SAY YES');
  for (const file of ['/setup.md', '/install.sh']) await expect(page.locator(`section[aria-labelledby="install"] a[href="${file}"]`)).toHaveCount(1);
});

test('no page breaks the address in the line, and Copy moves nothing', async ({ page }) => {
  for (const outcome of ['resolve', 'reject']) {
    for (const width of [360, 390, 768, 1440]) {
      await page.setViewportSize({ width, height: 900 });
      for (const path of ['/', '/guide/']) {
        await page.goto(at(path));
        await page.evaluate((how) => Object.defineProperty(navigator, 'clipboard', { configurable: true, value: { writeText: () => Promise[how]() } }), outcome);
        for (const line of await page.locator('.agent-ask').all()) {
          const address = line.locator('.nw').first();
          expect(await address.evaluate((span) => span.getClientRects().length), `${path} at ${width}`).toBe(1);
          const boxes = () => line.evaluate((node) => [node, ...node.children].map((e) => { const r = e.getBoundingClientRect(); return [r.x, r.width, r.height].map((n) => n.toFixed(2)); }));
          const before = await boxes();
          await line.locator('.copy').click();
          await expect(line.locator('.copy')).toHaveText(outcome === 'resolve' ? 'Copied' : 'Select it');
          expect(await boxes(), `${path} at ${width}`).toEqual(before);
        }
      }
    }
  }
});

// The width of a Copy button comes from its longest text, not from a number:
// the fonts of another computer can be wider. So each button gets wider
// letters here, and must keep its place and its size with each of its texts.
test('no Copy button of the site changes its size with its text, also with wider letters', async ({ page }) => {
  for (const width of [360, 390, 768, 1440]) {
    await page.setViewportSize({ width, height: 900 });
    for (const path of ['/', ...GUIDE]) {
      await page.goto(at(path));
      const { count, moved } = await page.evaluate(() => {
        const moved = [];
        const buttons = [...document.querySelectorAll('.copy')].filter((button) => button.checkVisibility());
        for (const button of buttons) {
          for (const [spacing, scale] of [['0px', 1], ['4px', 1], ['0px', 1.5]]) {
            button.style.letterSpacing = spacing;
            button.style.fontSize = '';
            button.style.fontSize = `${Number.parseFloat(getComputedStyle(button).fontSize) * scale}px`;
            const sizes = ['Copy', 'Copied', 'Select it'].map((text) => {
              button.textContent = text;
              return [button.parentElement, ...button.parentElement.children].map((e) => {
                const r = e.getBoundingClientRect();
                return [r.x, r.width, r.height].map((n) => n.toFixed(2)).join(' ');
              }).join(', ');
            });
            button.textContent = 'Copy';
            if (new Set(sizes).size > 1) moved.push(`${button.dataset.copy.slice(0, 30)} (${spacing}, ${scale}): ${sizes.join(' | ')}`);
          }
          button.removeAttribute('style');
        }
        return { count: buttons.length, moved };
      });
      if (GUIDE.indexOf(path) < 7) expect(count, path).toBeGreaterThan(0);
      expect(moved, `${path} at ${width}`).toEqual([]);
    }
  }
});

// No line of the list breaks on a phone: its shape is what the person
// compares with the list of the agent.
test('no line of the list breaks on a phone', async ({ page }) => {
  for (const width of [360, 390]) {
    await page.setViewportSize({ width, height: 800 });
    await page.goto(at('/docs/agents'));
    const list = page.locator('#list + pre code');
    const [lines, rows] = await list.evaluate((code) => {
      const height = Number.parseFloat(getComputedStyle(code.parentElement).lineHeight);
      const range = document.createRange();
      range.selectNodeContents(code);
      return [code.textContent.split('\n').length, Math.round(range.getBoundingClientRect().height / height)];
    });
    expect(rows, `at ${width}`).toBe(lines);
  }
});

test('/setup.md is markdown with the version of the site, and a browser shows it', async ({ page, request }) => {
  const answer = await request.get(at('/setup.md'));
  expect(answer.status()).toBe(200);
  expect(answer.headers()['content-type']).toBe('text/markdown; charset=utf-8');
  const text = await answer.text();
  const version = /SITE_VERSION="([^"]+)"/.exec(await (await request.get(at('/install.sh'))).text())[1];
  expect(text).toContain(version);
  expect(text).not.toContain('{{');
  await page.goto(at('/setup.md'));
  await expect(page.locator('body')).toContainText('Show the list of step 2, then stop.');
});

// How a robot finds the pages for agents (D696).
test('each page names llms.txt, the footer links to it, and robots.txt names the sitemap', async ({ page, request }) => {
  for (const path of PAGES) {
    const answer = await page.goto(at(path));
    expect(answer.headers().link, path).toBe('</llms.txt>; rel="describedby"; type="text/plain"');
    await expect(page.locator('head link[rel="describedby"]'), path).toHaveAttribute('href', '/llms.txt');
    const agents = page.getByRole('navigation', { name: 'For agents' });
    expect(await agents.locator('a').evaluateAll((all) => all.map((a) => a.getAttribute('href'))), path).toEqual(['/setup.md', '/llms.txt']);
  }
  const robots = await (await request.get(at('/robots.txt'))).text();
  expect(robots).toMatch(/^Sitemap: https:\/\/[a-z]+\.dev\/sitemap\.xml$/m);
  const sitemap = await request.get(at('/sitemap.xml'));
  expect(sitemap.headers()['content-type']).toBe('application/xml; charset=utf-8');
  const pages = [...(await sitemap.text()).matchAll(/<loc>https:\/\/[a-z]+\.dev([^<]*)<\/loc>/g)].map(([, path]) => path);
  expect(pages.sort()).toEqual(PAGES.filter((path) => !MOVED.includes(path)).sort());
  expect(await (await request.get(at('/llms.txt'))).text()).toMatch(/follow\s+https:\/\/[a-z]+\.dev\/setup\.md\./);
});

test.describe('without JavaScript', () => {
  test.use({ javaScriptEnabled: false });

  test('the line is a text that a person can select', async ({ page }) => {
    await page.goto(at('/'));
    await expect(page.locator('#install .agent-ask code')).toHaveText(LINE);
    await expect(page.locator('#install .agent-ask .copy')).toBeHidden();
    expect(await page.locator('#install .agent-ask code').evaluate((code) => getComputedStyle(code).userSelect || getComputedStyle(code).webkitUserSelect)).not.toBe('none');
  });
});
