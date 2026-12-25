// The size of the page (12g, "The size and the speed"). Each limit
// measures one thing (D336, D338): the page of `example-fleet` with
// `example-fleet-before` as the compared point has at most 285 KB of data
// and HTML, without its style and its script; and the style and the
// script of a page, without the data, are at most 211.5 KB. This test
// measures the page of `open --out` (mode `file`) and the local page of
// `open` (mode `local`); the Rust test of the view crate also measures
// the view of the share service. 1 KB is 1000 bytes.

const fs = require('node:fs');
const { test, expect } = require('@playwright/test');
const { pages } = require('../support/page');

const PAGE_LIMIT = 285_000;
const CODE_LIMIT = 211_500;

// The bytes of each inline block except the data block: the script of
// the ground, the style and the main script.
function codeBytes(text) {
  let bytes = 0;
  let found = 0;
  const blocks = /<(script|style)(\s[^>]*)?>([\s\S]*?)<\/\1>/g;
  for (let m = blocks.exec(text); m !== null; m = blocks.exec(text)) {
    if ((m[2] || '').includes('application/json')) continue;
    bytes += Buffer.byteLength(m[3], 'utf8');
    found += 1;
  }
  expect(found).toBe(3);
  return bytes;
}

test('the data and the HTML of the page of example-fleet are at most 285 KB', () => {
  const page = fs.readFileSync(pages().fleet);
  const size = page.length - codeBytes(page.toString('utf8'));
  console.log(`the page of example-fleet: ${page.length} bytes, ${size} without its style and its script`);
  expect(size, `the page has ${size} bytes without its style and its script`).toBeLessThanOrEqual(PAGE_LIMIT);
});

for (const [mode, name] of [['file', 'fleet'], ['local', 'shopLocal']]) {
  test(`the style and the script of a page of the mode ${mode} are at most 211.5 KB together`, () => {
    const bytes = codeBytes(fs.readFileSync(pages()[name], 'utf8'));
    console.log(`the style and the script of the mode ${mode}: ${bytes} bytes`);
    expect(bytes, `the style and the script have ${bytes} bytes`).toBeLessThanOrEqual(CODE_LIMIT);
  });
}
