// The tests of the page (16b, "The page"; 12g, "The tests"): each runs in
// Chromium, Firefox and WebKit. The tests of the page file itself (the
// size, the privacy rules), of the start of the service and of the specs
// need no browser and run one time. A test that fails only sometimes is a
// defect: no retry.

const { defineConfig } = require('@playwright/test');

const FILE_TESTS = /(privacy|service-start|page-errors|size|tree-rows|tree-files)\.spec\.js$/;

module.exports = defineConfig({
  testDir: './specs',
  globalSetup: require.resolve('./support/setup.js'),
  forbidOnly: Boolean(process.env.CI),
  retries: 0,
  timeout: 60_000,
  reporter: [['list']],
  use: {
    viewport: { width: 1440, height: 900 },
    // No test downloads a browser or uses the network (16b).
    offline: true,
  },
  projects: [
    { name: 'page-file', testMatch: FILE_TESTS },
    { name: 'chromium', testIgnore: FILE_TESTS, use: { browserName: 'chromium' } },
    { name: 'firefox', testIgnore: FILE_TESTS, use: { browserName: 'firefox' } },
    { name: 'webkit', testIgnore: FILE_TESTS, use: { browserName: 'webkit' } },
  ],
});
module.exports.FILE_TESTS = FILE_TESTS;
