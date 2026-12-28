// The button `Share` of a local page (12f, "Share"; 14c, "Share from the
// page"; D192 to D195) against the local share service, in Chromium,
// Firefox and WebKit: no request before the click; after it, only the
// locked map goes to the service of the page; the link is copied (or
// shown in a selected field), opens the map at its position, and the
// button Delete link deletes it; with the service down, the page shows
// the reason and the command.

const { test, expect } = require('../support/test');
const { NAME } = require('../support/repo');
const { pages, fileUrl, snapshot, snapshotText, shown } = require('../support/page');

// The page sends to the service on localhost: it needs its network.
test.use({ offline: false });

const origin = () => JSON.parse(process.env.PAGE_TESTS_SERVICE).origin;
const RECORD = `${NAME}.shares`;
const LINK = /^(http:\/\/127\.0\.0\.1:\d+)\/s\/([A-Za-z0-9_-]{22})#k=([A-Za-z0-9_-]{43})(&.*)?$/;
const minute = (text) => `${text.slice(0, 10)} ${text.slice(11, 16)} UTC`;

// The one message of the console that is allowed, only in Firefox (16b).
const FIREFOX_STREAM_NOTE = /^\[JavaScript Warning: "The execution of microtasks on this page was reordered to avoid unsafe execution\." \{file: "[^"]*" line: 0\}\]$/;

// Records each error of the script, each message of the console, each
// violation of the content policy, and each request with its body.
async function watch(page, file, allowed = null) {
  const problems = [];
  const requests = [];
  const firefox = page.context().browser().browserType().name() === 'firefox';
  page.on('pageerror', (error) => problems.push(`error of the script: ${error.message}`));
  page.on('console', (message) => {
    const text = message.text();
    if (firefox && message.type() === 'warning' && FIREFOX_STREAM_NOTE.test(text)) return;
    if (allowed && allowed.test(text)) return;
    problems.push(`console ${message.type()}: ${text}`);
  });
  page.on('request', (request) => {
    if (request.url().split('#')[0] !== fileUrl(file)) {
      requests.push({ method: request.method(), url: request.url(), body: request.postDataBuffer() });
    }
  });
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (event) => {
      window.__violations = (window.__violations || []).concat(`${event.violatedDirective} ${event.blockedURI}`);
    });
  });
  return {
    requests,
    async problems() {
      const violations = await page.evaluate(() => window.__violations || []).catch(() => []);
      return problems.concat(violations.map((text) => `violation of the content policy: ${text}`));
    },
  };
}

// A stand-in of the clipboard: `write` with a `ClipboardItem` (its text
// can come later, as a promise), `writeText`, or a clipboard that refuses.
async function clipboard(page, how) {
  await page.addInitScript((kind) => {
    const keep = (text) => {
      window.__copied = text;
      return kind === 'refuses' ? Promise.reject(new Error('refused')) : Promise.resolve();
    };
    const write = async (items) => keep(await (await items[0].getType('text/plain')).text());
    const board = kind === 'text' ? { writeText: keep } : { write, writeText: keep };
    Object.defineProperty(Navigator.prototype, 'clipboard', { configurable: true, get: () => board });
  }, how);
}

async function open(page, file, hash) {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(`${fileUrl(file)}#${hash}`);
  await page.locator('#map .box').first().waitFor();
}

const kept = (page) => page.evaluate((key) => window.localStorage.getItem(key), RECORD);

test('Share sends only the locked map, after the click, copies the link, and Delete link deletes it', async ({ page, context }) => {
  const file = pages().shopSend;
  const watched = await watch(page, file);
  await clipboard(page, 'item');
  await open(page, file, 'sel=crate:shop-api');
  await expect(page.locator('#share')).toHaveText('Share');
  // No request before the click (D192).
  await page.waitForTimeout(1000);
  expect(watched.requests).toEqual([]);

  await page.click('#share');
  await expect(page.locator('#tip strong')).toHaveText('Link copied.');
  const link = await page.evaluate(() => window.__copied);
  const [, service, id, key, position] = LINK.exec(link) || [];
  expect(service, link).toBe(origin());
  // The first picture shows the crate (33j).
  expect(position).toBe('&sel=crate:shop-api');
  // The kept delete token: never the key.
  const list = JSON.parse(await kept(page));
  expect(list.map((item) => Object.keys(item))).toEqual([['id', 'service', 'token', 'expires']]);
  expect(list[0]).toMatchObject({ id, service: origin() });
  expect(list[0].token).toMatch(/^[A-Za-z0-9_-]{43}$/);
  expect(JSON.stringify(list).includes(key)).toBe(false);
  await expect(page.locator('#tip')).toHaveText(
    `Link copied. Each person who has this link can open the map and read the names of the files.The link stops on ${minute(list[0].expires)}.Delete linkClose`,
  );
  // One request, to the service, with only locked bytes.
  expect(watched.requests.map((r) => `${r.method} ${r.url}`)).toEqual([`POST ${origin()}/api/v1/shares`]);
  const body = watched.requests[0].body;
  expect(body.subarray(0, 4).toString('latin1')).toBe('IKS1');
  const words = body.toString('latin1');
  // The locked bytes are random: a short name such as `repo` alone can be
  // there by chance, so the test looks for it with its key.
  const named = `"repository":${JSON.stringify(snapshot(file).repository)}`;
  expect(snapshotText(file)).toContain(named);
  for (const text of ['shop-api', 'example-shop', named, key]) expect(words.includes(text), text).toBe(false);

  // The link opens the map at its position.
  const reader = await context.newPage();
  await reader.goto(link);
  await reader.locator('#map .box').first().waitFor();
  expect((await shown(reader)).sel).toBe('crate:shop-api');

  // Delete link deletes the share and its kept token.
  await page.locator('#tip').getByRole('button', { name: 'Delete link' }).click();
  await expect(page.locator('#tip')).toHaveText('Link deleted. Nobody can open the map with it now.Close');
  expect(JSON.parse(await kept(page))).toEqual([]);
  expect(watched.requests.map((r) => `${r.method} ${r.url}`)).toEqual([
    `POST ${origin()}/api/v1/shares`,
    `DELETE ${origin()}/api/v1/shares/${id}`,
  ]);
  const later = await context.newPage();
  const gone = await later.goto(link);
  expect(gone.status()).toBe(404);
  await expect(later.locator('main .message')).toHaveText('This shared map does not exist. Its link may have stopped, or the person who shared it deleted it.');
  await page.locator('#tip').getByRole('button', { name: 'Close' }).click();
  await expect(page.locator('#tip')).toBeHidden();
  expect(await watched.problems()).toEqual([]);
});

test('with no ClipboardItem, Share copies the link with writeText', async ({ page }) => {
  const file = pages().shopSend;
  const watched = await watch(page, file);
  await clipboard(page, 'text');
  await open(page, file, '');
  await page.click('#share');
  await expect(page.locator('#tip strong')).toHaveText('Link copied.');
  const link = await page.evaluate(() => window.__copied);
  expect(LINK.exec(link)[4]).toBeUndefined();
  expect(await watched.problems()).toEqual([]);
});

test('when the browser does not copy, the link is in a selected field; with no storage the message says so', async ({ page }) => {
  const file = pages().shopSend;
  const watched = await watch(page, file);
  await clipboard(page, 'refuses');
  await page.addInitScript(() => {
    Object.defineProperty(window, 'localStorage', { configurable: true, get: () => { throw new Error('no storage'); } });
  });
  await open(page, file, 'view=impact');
  await page.click('#share');
  const field = page.locator('#tip input');
  await expect(field).toBeVisible();
  const link = await field.inputValue();
  expect(LINK.exec(link)[4]).toBe('&view=impact');
  await expect(field).toHaveAttribute('readonly', '');
  expect(await field.evaluate((node) => document.activeElement === node
    && node.selectionStart === 0 && node.selectionEnd === node.value.length)).toBe(true);
  await expect(page.locator('#tip')).toContainText('The browser did not copy the link. Copy it from here.');
  await expect(page.locator('#tip')).toContainText('This browser did not keep the delete key: only this message can delete the link.');
  // The link can still be deleted from the message.
  await page.locator('#tip').getByRole('button', { name: 'Delete link' }).click();
  await expect(page.locator('#tip strong')).toHaveText('Link deleted.');
  expect(await watched.problems()).toEqual([]);
});

test('with the share service down, Share shows the reason and the command', async ({ page }) => {
  const file = pages().shopDown;
  const closed = process.env.PAGE_TESTS_CLOSED;
  // The browser reports the refused connection in the console.
  const watched = await watch(page, file, /ERR_CONNECTION_REFUSED|Could not connect|Failed to load resource|NetworkError|CORS request did not succeed|due to access control checks/);
  await clipboard(page, 'item');
  await open(page, file, 'sel=crate:shop-api');
  await page.click('#share');
  await expect(page.locator('#tip strong')).toHaveText('The map was not shared.');
  await expect(page.locator('#tip')).toHaveText(
    `The map was not shared. The page could not reach the share service at ${closed}.To share it, run:${NAME} share 'sel=crate:shop-api' --service ${closed}Close`,
  );
  expect(await page.evaluate(() => window.__copied)).toBeUndefined();
  expect(watched.requests.every((r) => r.url.startsWith(`${closed}/`))).toBe(true);
  expect(await watched.problems()).toEqual([]);
});

test('the page of open --out and its button Share position send nothing', async ({ page }) => {
  const file = pages().shop;
  const watched = await watch(page, file);
  await clipboard(page, 'item');
  await open(page, file, '');
  await expect(page.locator('#share')).toHaveText('Share position');
  await page.click('#share');
  await expect(page.locator('#tip strong')).toHaveText('Link copied.');
  expect(watched.requests).toEqual([]);
  expect(await watched.problems()).toEqual([]);
});

test('the real clipboard of Chromium gets the link', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'Playwright reads the clipboard only in Chromium');
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  const file = pages().shopSend;
  const watched = await watch(page, file);
  await open(page, file, '');
  await page.click('#share');
  await expect(page.locator('#tip strong')).toHaveText('Link copied.');
  const link = await page.evaluate(() => navigator.clipboard.readText());
  expect(LINK.test(link), link).toBe(true);
  expect(await watched.problems()).toEqual([]);
});
