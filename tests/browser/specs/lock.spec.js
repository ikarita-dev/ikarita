// The tests of the unlock in the browser (14d, "Tests", 2, 3 and 4), and
// of the lock of the button Share (14d, "Tests", 8), through the test page
// of the lock of the view crate, with the one test vector of the share
// crate, in Chromium, Firefox and WebKit.

const fs = require('node:fs');
const { test, expect } = require('@playwright/test');
const { testPageUrl, vector, hexBytes, fleetLocked, unlockWithTool } = require('../support/lock');
const { pages, snapshot } = require('../support/page');

// The one message of the console that is allowed: Firefox writes this
// warning for each stream of the Streams API that a page makes (also a
// bare `new TransformStream()`), so for each `DecompressionStream`. It is
// a note of the browser on its own work, not a defect of the page (16b).
const FIREFOX_STREAM_NOTE = /^\[JavaScript Warning: "The execution of microtasks on this page was reordered to avoid unsafe execution\." \{file: "[^"]*" line: 0\}\]$/;

function allowed(page, message) {
  return page.context().browser().browserType().name() === 'firefox'
    && message.type() === 'warning' && FIREFOX_STREAM_NOTE.test(message.text());
}

// Opens the test page, and records each error of the script and each
// message of the console (12g, 1).
async function openTestPage(page) {
  const problems = [];
  page.on('pageerror', (error) => problems.push(`error of the script: ${error.message}`));
  page.on('console', (message) => {
    if (!allowed(page, message)) problems.push(`console ${message.type()}: ${message.text()}`);
  });
  await page.goto(testPageUrl());
  await page.waitForFunction(() => window.lockReady !== undefined);
  return problems;
}

function unlockIn(page, locked, keyText) {
  return page.evaluate(([bytes, key]) => window.lockTest(bytes, key), [Buffer.from(locked).toString('base64'), keyText]);
}

test('the test page is a secure context with each feature of the unlock', async ({ page }) => {
  const problems = await openTestPage(page);
  expect(await page.evaluate(() => window.lockReady)).toEqual({ features: true, secure: true });
  expect(problems).toEqual([]);
});

test('the unlock of the test vector gives its plain text', async ({ page }) => {
  const problems = await openTestPage(page);
  const v = vector();
  const result = await unlockIn(page, hexBytes(v.locked), v.keyText);
  expect(result).toEqual({ plain: hexBytes(v.plain).toString('utf8'), size: hexBytes(v.plain).length });
  expect(await page.locator('#result').textContent()).toBe(JSON.stringify(result));
  expect(problems).toEqual([]);
});

test('the unlock of the snapshot of example-fleet that the tool locked gives its plain text', async ({ page }) => {
  const problems = await openTestPage(page);
  const locked = fleetLocked();
  const plain = fs.readFileSync(locked.plain, 'utf8');
  const result = await unlockIn(page, fs.readFileSync(locked.locked), locked.key);
  expect(result.error).toBeUndefined();
  expect(result.size).toBe(Buffer.byteLength(plain));
  expect(result.plain === plain).toBe(true);
  expect(JSON.parse(result.plain)).toEqual(snapshot(pages().fleet));
  expect(problems).toEqual([]);
});

test('a changed byte at each offset, and a wrong key, make the unlock fail', async ({ page }) => {
  const problems = await openTestPage(page);
  const v = vector();
  const locked = hexBytes(v.locked);
  const results = await page.evaluate(async ([base64, key]) => {
    const out = [];
    for (let at = 0; at < atob(base64).length; at += 1) {
      const bytes = Uint8Array.from(atob(base64), (c) => c.charCodeAt(0));
      bytes[at] ^= 0x01;
      out.push((await window.lockTest(btoa(String.fromCharCode(...bytes)), key)).error);
    }
    return out;
  }, [locked.toString('base64'), v.keyText]);
  expect(results).toEqual(Array(locked.length).fill('wrong-key'));
  // The last character of the key: one bit of the key changes.
  const wrongKey = `${v.keyText.slice(0, 42)}g`;
  expect(await unlockIn(page, locked, wrongKey)).toEqual({ error: 'wrong-key' });
  // Too short: 31 bytes.
  expect(await unlockIn(page, locked.subarray(0, 31), v.keyText)).toEqual({ error: 'wrong-key' });
  expect(problems).toEqual([]);
});

test('the key of a link is 43 characters of base64url with no unused bit', async ({ page }) => {
  await openTestPage(page);
  const v = vector();
  const checks = await page.evaluate((text) => [
    keyFromText(text) !== null && keyFromText(text).length === 32 && keyFromText(text)[31] === 31,
    keyFromText(text.slice(0, 42)),
    keyFromText(`${text}A`),
    keyFromText(`${text.slice(0, 42)}+`),
    // `h` has an unused bit set: not the canonical text of a key.
    keyFromText(`${text.slice(0, 42)}h`),
  ], v.keyText);
  expect(checks).toEqual([true, null, null, null, null]);
});

// Locked bytes of the layout IKS1 whose plain text is `size` spaces, made
// in the page with the key and the nonce of the vector (the tool refuses
// a plain text of more than 32 MiB), and the result of the unlock: the
// size of the plain text, or the error.
function unlockSpaces(page, size) {
  const v = vector();
  return page.evaluate(async ([count, keyHex, nonceHex, key]) => {
    const hex = (text) => Uint8Array.from(text.match(/../g), (pair) => parseInt(pair, 16));
    const plain = new Uint8Array(count).fill(0x20);
    const compressed = new Uint8Array(await new Response(new Blob([plain]).stream()
      .pipeThrough(new CompressionStream('deflate-raw'))).arrayBuffer());
    const secret = await crypto.subtle.importKey('raw', hex(keyHex), 'AES-GCM', false, ['encrypt']);
    const magic = new Uint8Array([0x49, 0x4b, 0x53, 0x31]);
    const sealed = new Uint8Array(await crypto.subtle.encrypt({
      name: 'AES-GCM', iv: hex(nonceHex), additionalData: magic, tagLength: 128,
    }, secret, compressed));
    const locked = new Uint8Array(16 + sealed.length);
    locked.set(magic, 0);
    locked.set(hex(nonceHex), 4);
    locked.set(sealed, 16);
    try {
      return { size: (await unlock(locked, keyFromText(key))).length };
    } catch (error) {
      return { error: error.message };
    }
  }, [size, v.key, v.nonce, v.keyText]);
}

test('a decompression of more than 32 MiB makes the unlock fail', async ({ page }) => {
  const problems = await openTestPage(page);
  expect(await unlockSpaces(page, 33554432)).toEqual({ size: 33554432 });
  expect(await unlockSpaces(page, 33554433)).toEqual({ error: 'wrong-key' });
  expect(problems).toEqual([]);
});

test('a browser with no DecompressionStream has not the features of the unlock', async ({ page }) => {
  await page.addInitScript(() => { delete window.DecompressionStream; });
  const problems = await openTestPage(page);
  expect(await page.evaluate(() => window.lockReady.features)).toBe(false);
  expect(problems).toEqual([]);
});

test('the seal of the button Share gives the bytes of the test vector (8)', async ({ page }) => {
  const problems = await openTestPage(page);
  const v = vector();
  const result = await page.evaluate(([c, k, n]) => window.sealTest(c, k, n), [v.compressed, v.key, v.nonce]);
  expect(result).toEqual({ locked: v.locked, keyText: v.keyText });
  expect(problems).toEqual([]);
});

test('the lock of the button Share opens with the unlock of the view and of the tool (8)', async ({ page }, testInfo) => {
  const problems = await openTestPage(page);
  const plain = fs.readFileSync(fleetLocked().plain, 'utf8');
  const first = await page.evaluate((text) => window.lockShareTest(text), plain);
  const second = await page.evaluate((text) => window.lockShareTest(text), plain);
  // A new key and a new nonce each time.
  expect(first.keyText).not.toBe(second.keyText);
  expect(Buffer.from(first.locked, 'base64').subarray(4, 16)).not.toEqual(Buffer.from(second.locked, 'base64').subarray(4, 16));
  const viewed = await page.evaluate(([bytes, key]) => window.lockTest(bytes, key), [first.locked, first.keyText]);
  expect(viewed.plain === plain).toBe(true);
  const file = testInfo.outputPath('share.locked');
  fs.writeFileSync(file, Buffer.from(first.locked, 'base64'));
  expect(unlockWithTool(file, first.keyText) === plain).toBe(true);
  expect(problems).toEqual([]);
});
