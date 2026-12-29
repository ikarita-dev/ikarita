// The old addresses of the site (39a): a link that a person saved still
// finds its section, and no page of the site uses an old address.

const { test, expect } = require('../support/test');
const { service, PAGES, MOVED } = require('../support/site');

// Each page of the guide of 0.1.0-alpha.54, with each of its sections.
const ADDRESSES = require('../support/old-addresses.json');
// Sections of an older guide, which had longer pages.
const OLDER = {
  '/guide/': ['agent', 'agent-list', 'by-hand', 'install', 'map', 'commit', 'open'],
  '/guide/use-it-with-your-agent': ['prompt', 'next', 'skill', 'before', 'after', 'describe', 'json', 'limits'],
};
const REDIRECTS = ['/guide/commands', '/guide/how-it-works', '/guide/shared-links'];

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const at = (path) => `${service().origin}${path}`;
const all = [ADDRESSES, OLDER].flatMap((group) => Object.entries(group));

for (const [path, ids] of all) {
  test(`${path} still leads to each of its ${ids.length} sections`, async ({ page }) => {
    for (const id of ids) {
      // A new page for each address, as from a saved link.
      await page.goto('about:blank');
      await page.goto(at(`${path}#${id}`));
      if (MOVED.includes(path)) await page.waitForURL((url) => url.pathname.startsWith('/docs/'));
      const { pathname, hash } = new URL(page.url());
      if (REDIRECTS.includes(path)) expect(pathname).toBe(path.replace('/guide/', '/docs/'));
      await expect(page.locator(hash || 'h1'), `${path}#${id}`).toHaveCount(1);
      if (hash && !MOVED.includes(path)) expect(hash).toBe(`#${id}`);
    }
  });
}

test('a page that moved has a link for each section without JavaScript, and is in no menu', async ({ request }) => {
  const texts = await Promise.all(['/', '/guide/', '/docs/', '/sitemap.xml', '/llms.txt', '/setup.md'].map(async (path) => (await request.get(at(path))).text()));
  for (const path of MOVED) {
    const text = await (await request.get(at(path))).text();
    for (const id of ADDRESSES[path]) expect(text, `${path}#${id}`).toMatch(new RegExp(`<li id="${id}"><a href="/docs/`));
  }
  for (const path of [...MOVED, ...REDIRECTS]) for (const text of texts) expect(text).not.toMatch(new RegExp(`${path}["#)<\\s]`));
});

test('no page of the site links to an old address', async ({ page }) => {
  for (const path of PAGES) {
    await page.goto(at(path));
    const links = await page.locator('a[href]').evaluateAll((own) => own.map((a) => a.getAttribute('href').split('#')[0]));
    expect(links.filter((link) => MOVED.includes(link) || REDIRECTS.includes(link)), path).toEqual([]);
  }
});
