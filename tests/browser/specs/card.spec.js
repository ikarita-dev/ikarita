// The card (12e), the links to the code, Share position (12f) and the page
// of a local file (12g, "Other tests of the page").

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('../support/test');
const { NAME } = require('../support/repo');
const { pages, snapshot, snapshotText, fileUrl, watch, open, shown, selectBox } = require('../support/page');

const headings = (page) => page.locator('.card .card-heading').evaluateAll((nodes) => nodes.map((node) => node.firstChild.textContent));

test('the card shows the selected part, opens it, grows and closes', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  // The crates are in the folder `crates/` (20a).
  await open(page, file, 'open=dir:crates');
  await selectBox(page, 'crate:shop-api');
  const card = page.locator('.card');
  await expect(card).toBeVisible();
  await expect(card).toHaveAttribute('role', 'region');
  await expect(card).toHaveAttribute('aria-label', 'Card of shop-api');
  expect(await headings(page)).toEqual(['What it does', 'Tags', 'Entry points and pages', 'Code', 'Uses', 'Used by']);
  await expect(card.locator('.stable-name code')).toHaveText('crate:shop-api');
  // The focus stays on the box; the button of the size makes it large.
  expect(await page.evaluate(() => document.activeElement.dataset.part)).toBe('crate:shop-api');
  await card.locator('.card-size:not(.card-fold)').click();
  await expect(card).toHaveClass(/large/);
  await expect(card.locator('.card-size:not(.card-fold)')).toHaveAttribute('aria-label', 'Make the card smaller');
  await card.locator('.card-size:not(.card-fold)').click();
  await card.getByRole('button', { name: /^Open · \d+ parts inside$/ }).click();
  expect(await shown(page)).toMatchObject({ open: 'crate:shop-api', sel: null, hash: 'open=crate:shop-api' });
  await expect(card).toBeHidden();
  // A related part in the card: its box is on the level, so it is selected.
  await selectBox(page, 'module:shop-api::routes');
  await card.locator('.uses .neighbour-part').first().click();
  const now = await shown(page);
  expect(now.open).toBe('crate:shop-api');
  expect(now.sel).not.toBe('module:shop-api::routes');
  await card.getByRole('button', { name: 'Close' }).click();
  await expect(card).toBeHidden();
  expect(await shown(page)).toMatchObject({ sel: null, hash: 'open=crate:shop-api' });
  expect(await watched.all()).toEqual([]);
});

// The head of each card: the name (the heading), then the kind line with
// its chips under it (D270). The box keeps the kind word above the name.
const headOrder = (page) => page.locator('.card .card-head').evaluate((head) =>
  [...head.children].slice(0, 2).map((node) => `${node.tagName.toLowerCase()}.${node.classList[0]}`));

test('each card has the name first and the kind line under it', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  const seen = new Set();
  for (const hash of ['', 'open=dir:crates', 'open=crate:shop-api', 'view=change&open=dir:crates']) {
    await open(page, file, hash);
    const parts = await page.locator('#map .box[data-part]:not(.path-box)').evaluateAll((boxes) => boxes.map((box) => box.dataset.part));
    for (const part of parts) {
      await selectBox(page, part);
      expect(await headOrder(page), part).toEqual(['h2.card-label', 'div.card-kind']);
      const classes = await page.locator(`#map .box[data-part="${part}"]`).getAttribute('class');
      seen.add(classes.split(' ').find((cls) => ['folder', 'store', 'outside', 'removed'].includes(cls)) || 'code');
    }
  }
  // The card of a removed part too.
  await open(page, file, 'view=change&sel=crate:shop-legacy-export');
  expect(await headOrder(page)).toEqual(['h2.card-label', 'div.card-kind']);
  await expect(page.getByRole('heading', { level: 2, name: 'shop-legacy-export' })).toBeVisible();
  expect([...seen].sort()).toEqual(expect.arrayContaining(['code', 'folder', 'outside', 'store']));
  // A box keeps the kind word above the name.
  const box = await page.locator('#map .box[data-part="crate:shop-api"] .text').evaluate((text) =>
    [...text.children].map((node) => node.className));
  expect(box.indexOf('l1')).toBeLessThan(box.indexOf('label'));
  expect(await watched.all()).toEqual([]);
});

test('the card of a removed part in the change view', async ({ page }) => {
  const file = pages().shop;
  const data = snapshot(file);
  const watched = await watch(page, file);
  await open(page, file, 'view=change&sel=crate:shop-legacy-export');
  const card = page.locator('.card');
  await expect(card.locator('.card-label')).toHaveClass(/removed/);
  await expect(card.locator('.removed-since')).toHaveText(`Removed since ${data.compared.commit.slice(0, 7)}.`);
  await expect(card.locator('.uses')).toContainText('None in this picture.');
  await expect(card.locator('.used-by')).toContainText('None in this picture.');
  await expect(card.getByRole('button', { name: /^Open/ })).toHaveCount(0);
  expect(await headings(page)).not.toContain('Entry points and pages');
  // The structure view does not show it: it is no longer selected.
  await page.click('#views [data-view="structure"]');
  expect(await shown(page)).toMatchObject({ view: 'structure', sel: null });
  expect(await watched.all()).toEqual([]);
});

for (const [key, linked] of [['shopGithub', true], ['shop', false]]) {
  test(`a place in the code is ${linked ? 'a link with a remote of GitHub that has the commit' : 'text with another remote'}`, async ({ page }) => {
    const file = pages()[key];
    const data = snapshot(file);
    const watched = await watch(page, file);
    await open(page, file, 'sel=crate:shop-api');
    const place = page.locator('.card .code .place');
    if (linked) {
      const href = `${data.codeLinks.now}${data.now.parts.find((part) => part.name === 'crate:shop-api').code.path}`;
      expect(await place.getAttribute('href')).toMatch(new RegExp(`^${href.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')}(#L\\d+)?$`));
      await expect(place).toHaveAttribute('target', '_blank');
      await expect(place).toHaveAttribute('rel', 'noopener noreferrer');
    } else {
      expect(data.codeLinks.now).toBeNull();
      expect(await place.evaluate((node) => node.tagName)).toBe('SPAN');
    }
    expect(await watched.all()).toEqual([]);
  });
}

// The map of a commit can come from a git folder that somebody else made: a
// browser resolves `..`, also as `%2e%2e`, and the link leaves the repository.
for (const [name, linked] of [['src/a..b.rs', true], ['src/.a/lib.rs', true], ['../../../../other/repo', false], ['src/..', false], ['./lib.rs', false]]) {
  test(`a place ${name} is ${linked ? 'a link' : 'only text'}`, async ({ page }, info) => {
    const from = pages().shopGithub;
    const text = snapshotText(from);
    const data = JSON.parse(text);
    data.now.parts.find((part) => part.name === 'crate:shop-api').code = { path: name, line: null };
    const file = info.outputPath('place.html');
    fs.writeFileSync(file, fs.readFileSync(from, 'utf8').replace(text, () => JSON.stringify(data)));
    await open(page, file, 'sel=crate:shop-api');
    const place = page.locator('.card .code .place');
    await expect(place).toHaveText(name);
    expect(await place.evaluate((node) => node.href || null)).toBe(linked ? `${data.codeLinks.now}${name}` : null);
  });
}

// A stand-in of the clipboard that keeps the text, or refuses it.
async function clipboard(page, works) {
  await page.addInitScript((ok) => {
    const writeText = (text) => {
      window.__copied = text;
      return ok ? Promise.resolve() : Promise.reject(new Error('refused'));
    };
    Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => ({ writeText }) });
  }, works);
}

for (const works of [true, false]) {
  test(`Share position in the mode file ${works ? 'copies the link' : 'shows the link when the browser refuses'}`, async ({ page }) => {
    const file = pages().shop;
    const watched = await watch(page, file);
    await clipboard(page, works);
    await open(page, file, 'open=crate:shop-api');
    await page.click('#share');
    const link = `${fileUrl(file)}#open=crate:shop-api`;
    await expect(page.locator('#tip')).toBeVisible();
    expect(await page.evaluate(() => window.__copied)).toBe(link);
    if (works) await expect(page.locator('#tip')).toHaveText('Link copied. Each person who can open this page opens it at this position.');
    else await expect(page.locator('#tip')).toHaveText(`The browser did not copy the link. Copy it from here.${link}`);
    expect(await watched.all()).toEqual([]);
  });
}

// With no network, the button `Share` of a local page with the default
// service shows the reason and the command (D192). No test reaches the
// real service: `fetch` of the page fails as with no network.
test('Share in the mode local with no network shows the reason and the command', async ({ page, browserName }) => {
  const file = pages().shopLocal;
  const watched = await watch(page, file);
  await clipboard(page, true);
  await page.addInitScript(() => {
    window.fetch = () => Promise.reject(new TypeError('no network'));
  });
  await open(page, file, '');
  await expect(page.locator('#share')).toHaveText('Share');
  await page.click('#share');
  await expect(page.locator('#tip')).toHaveText(
    `The map was not shared. The page could not reach the share service at https://${NAME}.dev.To share it, run:${NAME} shareClose`,
  );
  expect(await page.evaluate(() => window.__copied)).toBeUndefined();
  // In Firefox, the stream of the lock gives its one allowed note (16b).
  const note = /^1: console warning: \[JavaScript Warning: "The execution of microtasks on this page was reordered to avoid unsafe execution\."/;
  expect((await watched.all()).filter((text) => !(browserName === 'firefox' && note.test(text)))).toEqual([]);
});

test('the page opens from a file with no network and a localStorage that throws', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', { configurable: true, get: () => { throw new Error('no storage'); } });
  });
  await open(page, file, '');
  await page.click('#ground [data-ground="paper"]');
  await expect(page.locator('html')).toHaveAttribute('data-ground', 'paper');
  await page.click('#parts');
  await expect(page.locator('#aside')).toBeHidden();
  expect(page.url().startsWith('file:')).toBe(true);
  expect(await watched.all()).toEqual([]);
});

// The choice of the ground and of the tree is kept in two steps: a click
// writes the key, and a page load reads it. The test checks each step on
// its own. A reload right after the click is not a check of the page: in
// Chromium a write to localStorage reaches the store of the browser after
// the click, so a reload that starts at once can read the store before the
// write (seen as "ink" and no key after the reload, in about 1 of 150 runs
// under load). No wait can see that write from the test, so the test does
// not race it.
test('the switch of the ground and the button Parts write their choice to localStorage', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await open(page, file, '');
  const kept = () => page.evaluate((name) => [localStorage.getItem(`${name}.ground`), localStorage.getItem(`${name}.tree`)], NAME);
  expect(await kept()).toEqual([null, null]);
  await page.click('#ground [data-ground="paper"]');
  await page.click('#parts');
  expect(await kept()).toEqual(['paper', 'hidden']);
  await page.click('#ground [data-ground="ink"]');
  await page.click('#parts');
  expect(await kept()).toEqual(['ink', 'shown']);
  expect(await watched.all()).toEqual([]);
});

test('a page load starts on the kept ground and with the kept tree', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await page.addInitScript((name) => {
    localStorage.setItem(`${name}.ground`, 'paper');
    localStorage.setItem(`${name}.tree`, 'hidden');
  }, NAME);
  await open(page, file, '');
  await expect(page.locator('html')).toHaveAttribute('data-ground', 'paper');
  await expect(page.locator('#ground [data-ground="paper"]')).toHaveAttribute('aria-pressed', 'true');
  await expect(page.locator('#aside')).toBeHidden();
  await expect(page.locator('#parts')).toHaveAttribute('aria-pressed', 'false');
  // A reload reads the keys again (here the init script wrote them before
  // the first script of the page, so no write races the reload).
  await page.reload();
  await page.locator('#map .box').first().waitFor();
  await expect(page.locator('html')).toHaveAttribute('data-ground', 'paper');
  await expect(page.locator('#aside')).toBeHidden();
  expect(await watched.all()).toEqual([]);
});

// Another version, a cut text, and levels with something that is not there
// (14a, "The levels"): the page shows no half picture.
const inLevels = (from, to) => (text) => {
  const at = text.indexOf('"levels":[{"open":null,"width"');
  return text.slice(0, at) + text.slice(at).replace(from, to);
};
const BROKEN = {
  'another version': (text) => text.replace(/"snapshot":\d+/, '"snapshot":99'),
  'a cut text': (text) => text.replace(/("levels":\[\{"open":null,"width".{2000}).*?(<\/script>)/s, '$1$2'),
  'a part that is not there': inLevels(/("boxes":\[\{"part":)\d+/, '$199999'),
  'a box that is not there': inLevels('"boxes":[', '"boxes":[99999,'),
  'a line that is not there': inLevels('"lines":[', '"lines":[99999,'),
  'a level with no lines': inLevels('"lines":[', '"other":['),
};
for (const [name, change] of Object.entries(BROKEN)) {
  test(`a page whose data cannot be read shows the page of an error: ${name}`, async ({ page }, info) => {
    const broken = path.join(info.outputDir, 'broken.html');
    fs.mkdirSync(info.outputDir, { recursive: true });
    const text = fs.readFileSync(pages().shop, 'utf8');
    const at = text.indexOf('{"snapshot":');
    fs.writeFileSync(broken, text.slice(0, at) + change(text.slice(at)));
    expect(change(text.slice(at))).not.toBe(text.slice(at));
    const watched = await watch(page, broken);
    await page.goto(`${fileUrl(broken)}#`);
    await expect(page.locator('.error h1')).toHaveText('The map cannot be opened');
    await expect(page.locator('.error p')).toHaveText(`The data in this page cannot be read. Run "${NAME} open" again.`);
    await expect(page.locator('#map')).toBeHidden();
    await expect(page.locator('#ground')).toBeVisible();
    expect(await watched.all()).toEqual([]);
  });
}
