// The `test` of each spec that uses a browser (16b, "The page"): a test
// fails when a page, of any window that it opens, throws an error that the
// page does not catch.

const { test: base, expect } = require('@playwright/test');

const thrown = [];

const test = base.extend({
  errorsOfEachPage: [async ({ browser }, use) => {
    browser.on('context', (context) => context.on('weberror', (own) => {
      thrown.push(`${own.page()?.url()}: ${own.error().stack || own.error().message}`);
    }));
    await use();
  }, { scope: 'worker', auto: true }],
  noError: [async ({ errorsOfEachPage }, use) => {
    thrown.length = 0;
    await use(errorsOfEachPage);
    expect(thrown, 'errors that the page did not catch').toEqual([]);
  }, { auto: true }],
});

// The errors until now, for a test of a page that must fail: they are then
// not a fault of the test.
const takeErrors = () => thrown.splice(0);

module.exports = { test, expect, takeErrors };
