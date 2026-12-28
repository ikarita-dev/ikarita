// The tests of the shared page (14e, "Tests", 1 to 5) against the local
// share service (`wrangler dev`), in Chromium, Firefox and WebKit: a link
// opens at its position, the line with the dates of the answer, each
// message, the HTML of a snapshot drawn as text, the content policy, the
// headers and the requests of each page, and Share position.

const fs = require('node:fs');
const { test, expect } = require('../support/test');
const { shown } = require('../support/page');
const { IMAGE, SCRIPT } = require('../support/hostile');
const { olderVersions, VERSION } = require('../support/service');
const { NAME } = require('../support/repo');
const { hasVersionLine } = require('../support/older');

// The service runs on localhost: the page needs its network.
test.use({ offline: false });

const service = () => JSON.parse(process.env.PAGE_TESTS_SERVICE);
const share = (name) => service().shares[name];
const link = (name, after = null) => {
  const { id, key } = share(name);
  const hash = after === null ? `k=${key}` : after;
  return `${service().origin}/s/${id}#${hash}`;
};

// The messages of 14e, "The messages".
const MESSAGES = {
  'no-key': 'This link is not complete: the key after # is missing, so the map cannot be opened. Ask the person who shared it for the complete link.',
  'wrong-key': 'This link is not correct: its key does not open this map, or the data is damaged. Ask the person who shared it for the complete link.',
  'not-found': 'This shared map does not exist. Its link may have stopped, or the person who shared it deleted it.',
  stopped: (date) => `This shared link stopped on ${date} UTC. The person who shared it can share the map again.`,
  'no-feature': 'This browser cannot open a shared map. It needs the Web Crypto API and DecompressionStream with deflate-raw: Chrome or Edge 103, Firefox 113, Safari 16.4, or a newer version.',
  'no-network': 'The map could not be loaded. Check the network, then load the page again.',
  'service-error': 'The share service had an error. Load the page again later.',
  'unknown-format': 'This map has a format that this page does not know. Load the page again; if the message stays, report it.',
};

// The one message of the console that is allowed, only in Firefox (16b).
const FIREFOX_STREAM_NOTE = /^\[JavaScript Warning: "The execution of microtasks on this page was reordered to avoid unsafe execution\." \{file: "[^"]*" line: 0\}\]$/;

let sender = 0;

// Records each error of the script, each message of the console, each
// request to another origin, each dialog and each violation of the
// content policy (14e, "Tests", 3 and 4). Each test reads with its own
// address, so the limit of reads of one sender never stops a test.
async function watch(page) {
  const problems = [];
  const origin = service().origin;
  const firefox = page.context().browser().browserType().name() === 'firefox';
  sender += 1;
  await page.setExtraHTTPHeaders({ 'CF-Connecting-IP': `10.8.${process.pid % 250}.${sender % 250}` });
  page.on('pageerror', (error) => problems.push(`error of the script: ${error.message}`));
  page.on('console', (message) => {
    if (!(firefox && message.type() === 'warning' && FIREFOX_STREAM_NOTE.test(message.text()))) {
      const at = message.location() && message.location().url;
      problems.push(`console ${message.type()}: ${message.text()}${at ? ` (at ${at})` : ''}`);
    }
  });
  page.on('dialog', (dialog) => { problems.push(`dialog: ${dialog.message()}`); dialog.dismiss(); });
  page.on('request', (request) => {
    if (!request.url().startsWith(`${origin}/`)) problems.push(`request to ${request.url()}`);
  });
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (event) => {
      window.__violations = (window.__violations || []).concat(`${event.violatedDirective} ${event.blockedURI}`);
    });
  });
  return async () => {
    const violations = await page.evaluate(() => window.__violations || []).catch(() => []);
    return problems.concat(violations.map((text) => `violation of the content policy: ${text}`));
  };
}

// Opens a shared link and waits for the map.
async function openMap(page, url) {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(url);
  await page.locator('#map .box').first().waitFor();
}

// The heading and the message of the page of an error.
async function expectMessage(page, message) {
  await expect(page.locator('.stage .error h1')).toHaveText('The map cannot be opened');
  await expect(page.locator('.stage .error p')).toHaveText(message);
}

const minute = (text) => `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;

test('a share of a page of an older committed map has no line about it and no mark (D497)', async ({ page }) => {
  const problems = await watch(page);
  await openMap(page, link('map-older'));
  const button = page.locator('#facts .legend-button');
  await expect(button).not.toHaveClass(/\bolder\b/);
  await button.click();
  await expect(page.locator('#legend > :last-child')).toHaveText(`Version: ${NAME} ${VERSION}`);
  await expect(page.locator('#legend .legend-older')).toHaveCount(0);
  expect(await problems()).toEqual([]);
});

test('Close and a click on the map close the legend of a shared page (12c, D1075)', async ({ page }) => {
  const problems = await watch(page);
  await openMap(page, link('fleet'));
  const button = page.locator('#facts .legend-button');
  const legend = page.locator('#legend');
  await button.click();
  await legend.getByRole('button', { name: 'Close', exact: true }).click();
  await expect(legend).toBeHidden();
  await expect(button).toBeFocused();
  await button.click();
  await expect(legend).toBeVisible();
  // The top right corner of the stage is empty.
  const stage = await page.locator('#stage').boundingBox();
  await page.mouse.click(stage.x + stage.width - 8, stage.y + 8);
  await expect(legend).toBeHidden();
  expect(await problems()).toEqual([]);
});

test('the card of a shared page folds to one line and comes back (12e, D1076)', async ({ page }) => {
  const problems = await watch(page);
  await openMap(page, link('fleet'));
  await page.locator('#map .boxes > .box').first().click();
  const card = page.locator('.card');
  const hash = await page.evaluate(() => window.location.hash);
  await card.getByRole('button', { name: 'Fold the card' }).press('Enter');
  await expect(card.getByRole('button', { name: 'Show the card' })).toBeFocused();
  await expect(card.locator('.card-section').first()).toBeHidden();
  await expect(card.locator('h2')).toBeVisible();
  expect(await page.evaluate(() => window.location.hash)).toBe(hash);
  await page.keyboard.press('Enter');
  await expect(card.locator('.card-section').first()).toBeVisible();
  expect(await problems()).toEqual([]);
});

test('a link opens at its position, with the line of a shared page', async ({ page }) => {
  const problems = await watch(page);
  const snapshot = JSON.parse(fs.readFileSync(share('fleet').plain, 'utf8'));
  const open = snapshot.levels.find((level) => level.open !== null).open;
  const position = `view=impact&open=${open}`;
  await openMap(page, link('fleet', `k=${share('fleet').key}&${position}`));
  const now = await shown(page);
  expect([now.view, now.open]).toEqual(['impact', open]);
  expect(now.hash.startsWith(`k=${share('fleet').key}&`)).toBe(true);
  let commit = snapshot.commit ? `commit ${snapshot.commit.id.slice(0, 7)}` : 'no commit yet';
  if (snapshot.commit && snapshot.uncommitted) commit += ', with changes that are not committed';
  await expect(page.locator('#note .snapshot')).toHaveText(
    `Shared snapshot · ${commit} · made ${minute(snapshot.made)} · this link stops on ${minute(share('fleet').expires)}`,
  );
  // The legend names the version of the view of the share (D345).
  await page.click('#facts .legend-button');
  await expect(page.locator('#legend > :last-child')).toHaveText(`Version: ${NAME} ${VERSION}`);
  await page.click('#facts .legend-button');
  // Home is only the key, and stays home after a reload.
  await page.click('#home');
  expect((await shown(page)).hash).toBe(`k=${share('fleet').key}`);
  await page.reload();
  await page.locator('#map .box').first().waitFor();
  expect(await shown(page)).toMatchObject({ view: 'structure', sel: null, hash: `k=${share('fleet').key}` });
  expect(await problems()).toEqual([]);
});

test('the link that share printed opens at its position, with the dates of the answer (14c, 1)', async ({ page }) => {
  const problems = await watch(page);
  const { text, json, position } = service().tool;
  // The text output: line 2 is the link alone.
  const printed = text.split('\n')[1];
  expect(printed).toMatch(new RegExp(`^${service().origin}/s/[A-Za-z0-9_-]{22}#k=[A-Za-z0-9_-]{43}&`));
  expect(printed.endsWith(`&${position}`)).toBe(true);
  expect(text.split('\n')[3]).toMatch(/^The link stops on \d{4}-\d{2}-\d{2} \(UTC\)\. To delete it before: /);
  // The link of the JSON result, as a person copies it.
  await openMap(page, json.link);
  const now = await shown(page);
  const open = position.split('open=')[1];
  expect([now.view, now.open]).toEqual(['impact', open]);
  const commit = `commit ${json.commit.id.slice(0, 7)}`;
  const line = await page.locator('#note .snapshot').textContent();
  const made = new RegExp(`^Shared snapshot · ${commit} · made (\\d{4}-\\d{2}-\\d{2} \\d{2}:\\d{2}) UTC · this link stops on ${minute(json.expires)}$`).exec(line);
  expect(made, line).not.toBeNull();
  // The snapshot was made before the service stored it.
  expect(made[1] <= minute(json.created).slice(0, 16)).toBe(true);
  expect(await problems()).toEqual([]);
});

for (const works of [true, false]) {
  test(`Share position in a shared page ${works ? 'copies the full link' : 'shows it when the browser refuses'}`, async ({ page }) => {
    const problems = await watch(page);
    await page.addInitScript((ok) => {
      const writeText = (text) => {
        window.__copied = text;
        return ok ? Promise.resolve() : Promise.reject(new Error('refused'));
      };
      Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => ({ writeText }) });
    }, works);
    const full = link('fleet', `k=${share('fleet').key}&view=change`);
    await openMap(page, full);
    await page.click('#share');
    expect(await page.evaluate(() => window.__copied)).toBe(full);
    if (works) await expect(page.locator('#tip')).toHaveText('Link copied. Each person who has this link can open the map.');
    else await expect(page.locator('#tip')).toHaveText(`The browser did not copy the link. Copy it from here.${full}`);
    expect(await problems()).toEqual([]);
  });
}

test('the HTML of a snapshot is drawn as text', async ({ page }) => {
  const problems = await watch(page);
  // The crates, with their descriptions, are in the folder `crates/`.
  await openMap(page, link('hostile', `k=${share('hostile').key}&open=dir:crates`));
  const box = page.locator('#map .box:not(.path-box)').first();
  await box.focus();
  await page.keyboard.press('Enter');
  await expect(page.locator('#map .box.selected')).toHaveCount(1);
  const found = await page.evaluate(() => ({
    images: document.querySelectorAll('img').length,
    scripts: [...document.querySelectorAll('script')].map((script) => script.getAttribute('src')),
    handlers: [...document.querySelectorAll('*')].filter((node) => [...node.attributes].some((a) => a.name.startsWith('on'))).length,
    text: document.body.textContent,
  }));
  expect(found.images).toBe(0);
  expect(found.scripts.every((src) => src && src.startsWith('/v/'))).toBe(true);
  expect(found.scripts).toHaveLength(2);
  expect(found.handlers).toBe(0);
  expect(found.text).toContain(IMAGE);
  expect(found.text).toContain(SCRIPT);
  expect(await problems()).toEqual([]);
});

// The view of a version never changes, so a share of an older version still
// opens after the format of the map data went from 1 to 2, to 3, to 4, to 5,
// to 6, to 7, to 8 and to 9 (D84, D214, D291, D316, D412, D543, D548, D575, D770). From 0.1.0-alpha.6 the first
// box can be a folder. A share of 0.1.0-alpha.8 or 0.1.0-alpha.9 holds a snapshot 6,
// and a share of 0.1.0-alpha.10, 0.1.0-alpha.11 or 0.1.0-alpha.12 a
// snapshot 7 with map data of format 4 (D360, D368); a share of
// 0.1.0-alpha.13 to 0.1.0-alpha.17 holds a snapshot 7 with map data of
// format 5 (D412), and a share of 0.1.0-alpha.18 a snapshot 8 with format 6
// (D543), and a share of 0.1.0-alpha.19 a snapshot 9 with format 7 (D548).
// 0.1.0-alpha.20 to 0.1.0-alpha.26 write a snapshot 10 with format 8 (D575), and
// 0.1.0-alpha.27 a snapshot 12 with format 9 (D770), 0.1.0-alpha.28 a
// snapshot 13 (D786), 0.1.0-alpha.29 a snapshot 14 (D850),
// 0.1.0-alpha.30 a snapshot 15 (D849), 0.1.0-alpha.31 a snapshot 16 (D897),
// and 0.1.0-alpha.32 and 0.1.0-alpha.33 a snapshot 17 (D900), and
// 0.1.0-alpha.34 and 0.1.0-alpha.35 a snapshot 18 with format 10 (D914, D940). 0.1.0-alpha.36,
// 0.1.0-alpha.37 and 0.1.0-alpha.38 write a snapshot 19 (D959), and 0.1.0-alpha.39,
// 0.1.0-alpha.40 to 0.1.0-alpha.47 a snapshot 20. 0.1.0-alpha.48 and this version write a snapshot 21.
// Each share still opens with the view of its own version: the legend of
// 0.1.0-alpha.8 and older has no line `Version:`, and from 0.1.0-alpha.9
// the line names the version of the share (D345).
for (const version of olderVersions()) {
  test(`a share of ${version} opens with the view of its version`, async ({ page }) => {
    const problems = await watch(page);
    await openMap(page, link(`older-${version}`));
    const view = await page.evaluate(() => [...document.querySelectorAll('script[src]')].map((script) => script.getAttribute('src')));
    expect(view).toEqual([`/v/${version}/ground.js`, `/v/${version}/view.js`]);
    await expect(page.locator('#map .box .kind').first()).toHaveText(/^(crate|Go module|folder|D1 database|KV namespace|R2 bucket|queue|Durable Object)$/);
    await page.click('#facts .legend-button');
    await expect(page.locator('#legend')).toBeVisible();
    if (hasVersionLine(version)) {
      await expect(page.locator('#legend')).toContainText(`Version: ${NAME} ${version}`);
    } else {
      await expect(page.locator('#legend')).not.toContainText('Version:');
    }
    expect(await problems()).toEqual([]);
  });
}

test('each message of a shared page', async ({ page }) => {
  const problems = await watch(page);
  const api = `${service().origin}/api/v1/shares/${share('fleet').id}`;
  const cases = [
    ['no-key', link('fleet', 'view=change'), null],
    ['wrong-key', link('fleet', 'k=short'), null],
    ['wrong-key', link('fleet', 'k=AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8'), null],
    ['unknown-format', link('unknown'), null],
    ['not-found', link('fleet'), (route) => route.fulfill({ status: 404, contentType: 'application/json', body: '{"error":{"code":"not-found","message":"x"}}' })],
    ['stopped', link('fleet'), (route) => route.fulfill({ status: 410, contentType: 'application/json', body: '{"error":{"code":"stopped","message":"x","expires":"2027-01-12T08:15:42Z"}}' })],
    ['service-error', link('fleet'), (route) => route.fulfill({ status: 500, contentType: 'application/json', body: '{"error":{"code":"server-error","message":"x"}}' })],
    ['no-network', link('fleet'), (route) => route.abort('failed')],
  ];
  for (const [name, url, answer] of cases) {
    await page.unrouteAll();
    if (answer) await page.route(api, answer);
    await page.goto('about:blank');
    await page.goto(url);
    await expectMessage(page, name === 'stopped' ? MESSAGES.stopped('2027-01-12') : MESSAGES[name]);
    // The bar keeps the name and the ground; the aside stays.
    await expect(page.locator('#views')).toBeHidden();
    await expect(page.locator('#aside')).toBeVisible();
  }
  // The browser writes one line for each answer of the API that is not
  // 2xx, and for the request that the test aborts (no-network): each names
  // the address of the API. No other line is allowed.
  expect((await problems()).filter((text) => !(text.startsWith('console ') && text.includes(api)))).toEqual([]);
});

test('a browser with no DecompressionStream shows no-feature', async ({ page }) => {
  const problems = await watch(page);
  await page.addInitScript(() => { delete window.DecompressionStream; });
  await page.goto(link('fleet'));
  await expectMessage(page, MESSAGES['no-feature']);
  expect(await problems()).toEqual([]);
});

// Each page of the service: its status, its headers, no cookie, no request
// to another origin and no violation of the content policy (14e, "Tests",
// 3 and 4); the pages of an error have the words of the view.
// The pages of the site are in site.spec.js.
const VIEW_POLICY = "default-src 'none'; script-src 'self'; style-src 'self'; img-src 'self'; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'; require-trusted-types-for 'script'; trusted-types 'none'";
const SITE_POLICY = VIEW_POLICY.replace("connect-src 'self'", "font-src 'self'");
const PAGES = [
  ['the view', () => link('fleet'), 200, null],
  ['the page not-found', () => `${service().origin}/s/AAAAAAAAAAAAAAAAAAAAAA`, 404, () => MESSAGES['not-found']],
  // A share of one day for each browser: the first read of an expired
  // share deletes it.
  ['the page stopped', (browser) => link(`expired-${browser}`), 410, (browser) => MESSAGES.stopped(share(`expired-${browser}`).expires.slice(0, 10))],
  ['the page service-error', () => link('gone'), 500, () => MESSAGES['service-error']],
];
for (const [name, url, status, message] of PAGES) {
  test(`${name} has the headers of 14e and no violation`, async ({ page, browserName }) => {
    const problems = await watch(page);
    const answer = await page.goto(url(browserName));
    expect(answer.status()).toBe(status);
    const headers = answer.headers();
    expect(headers['content-security-policy']).toBe(message ? SITE_POLICY : VIEW_POLICY);
    expect(headers['referrer-policy']).toBe('no-referrer');
    expect(headers['x-content-type-options']).toBe('nosniff');
    expect(headers['cross-origin-opener-policy']).toBe('same-origin');
    expect(headers['cross-origin-embedder-policy']).toBe('require-corp');
    expect(headers['set-cookie']).toBeUndefined();
    if (message) {
      // A page of an error has the look of the site (D180) and the words
      // of the view.
      await expect(page.locator('main h1')).toHaveText('The map cannot be opened');
      await expect(page.locator('main .message')).toHaveText(message(browserName));
    } else {
      await page.locator('#map .box').first().waitFor();
      await page.click('#ground [data-ground="paper"]');
      await expect(page.locator('html')).toHaveAttribute('data-ground', 'paper');
    }
    // A page of an error has its status by design (14b); the one line of
    // the browser about that status of this page is not a defect.
    const note = (text) => status !== 200 && text.startsWith('console error: Failed to load resource: ')
      && text.includes(`${status}`) && text.endsWith(`(at ${url(browserName)})`);
    expect((await problems()).filter((text) => !note(text))).toEqual([]);
  });
}
