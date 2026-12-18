// The size of the page (12g, "The size and the speed"; D162): the page of
// `example-fleet` with `example-fleet-before` as the compared point is at
// most 465 KB (D261, D330), and its style and its script together, without the data,
// are at most 180 KB (D195, D262, D286). 1 KB is 1000 bytes.

const fs = require('node:fs');
const { test, expect } = require('@playwright/test');
const { pages } = require('../support/page');

const PAGE_LIMIT = 465_000;
const CODE_LIMIT = 180_000;

test('the page of example-fleet is at most 465 KB', () => {
  const size = fs.statSync(pages().fleet).size;
  expect(size, `the page has ${size} bytes`).toBeLessThanOrEqual(PAGE_LIMIT);
});

test('the style and the script of the page are at most 180 KB together', () => {
  const page = fs.readFileSync(pages().fleet);
  const text = page.toString('utf8');
  let bytes = 0;
  // Each inline block except the data block: the script of the ground, the
  // style and the main script.
  const blocks = /<(script|style)(\s[^>]*)?>([\s\S]*?)<\/\1>/g;
  let found = 0;
  for (let m = blocks.exec(text); m !== null; m = blocks.exec(text)) {
    if ((m[2] || '').includes('application/json')) continue;
    bytes += Buffer.byteLength(m[3], 'utf8');
    found += 1;
  }
  expect(found).toBe(3);
  expect(bytes, `the style and the script have ${bytes} bytes`).toBeLessThanOrEqual(CODE_LIMIT);
});
