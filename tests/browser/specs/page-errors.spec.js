// Each spec that uses a browser takes `test` from `support/test.js`, which
// fails on an error that a page does not catch (16b, "The page").

const fs = require('node:fs');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { FILE_TESTS } = require('../playwright.config');

test('no spec with a browser misses the errors of its pages', () => {
  const specs = fs.readdirSync(__dirname).filter((name) => !FILE_TESTS.test(`/${name}`));
  expect(specs.length).toBeGreaterThan(40);
  const others = specs.filter((name) => fs.readFileSync(path.join(__dirname, name), 'utf8').includes("require('@playwright/test')"));
  expect(others).toEqual([]);
});
