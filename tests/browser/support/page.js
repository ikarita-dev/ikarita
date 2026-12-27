// The helpers of the tests of the page: the pages that the global setup
// made, a watch on each error, message, request and violation of the
// content policy (12g, "The automatic check of the page", 1 and 2), the
// position text of 12f, and the move to a position.

const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { pathToFileURL } = require('node:url');

function pages() {
  return JSON.parse(process.env.PAGE_TESTS_PAGES);
}

function secrets() {
  return JSON.parse(process.env.PAGE_TESTS_SECRETS);
}

function fileUrl(file) {
  return pathToFileURL(file).href;
}

// The snapshot inside a page file (12a, "The data inside the page").
function snapshotText(file) {
  const page = fs.readFileSync(file, 'utf8');
  const start = page.indexOf('-data">');
  return page.slice(start + '-data">'.length, page.indexOf('</script>', start));
}

function snapshot(file) {
  return JSON.parse(snapshotText(file));
}

// The snapshot with complete levels, as the reader of the page makes them
// (14a, "The levels").
const { ROOT } = require('./repo');
const { readLevels } = vm.runInThisContext(`(() => { ${fs.readFileSync(path.join(ROOT, 'crates/view/files/js/data.js'), 'utf8')}\nreturn { readLevels }; })()`);
function complete(file) {
  const data = snapshot(file);
  readLevels(data);
  return data;
}

// The encoding of a value of the position (12f, "The text").
function encode(value) {
  return [...new TextEncoder().encode(value)].map((byte) => {
    const c = String.fromCharCode(byte);
    return byte < 128 && /[A-Za-z0-9\-._~:/@]/.test(c) ? c : `%${byte.toString(16).toUpperCase().padStart(2, '0')}`;
  }).join('');
}

// The canonical text of a position (12f).
function canonical({ view = 'structure', open, sel = null }, homeOpen) {
  const items = [];
  if (view !== 'structure') items.push(`view=${view}`);
  if (open !== homeOpen) items.push(`open=${open === null ? '' : encode(open)}`);
  if (sel !== null) items.push(`sel=${encode(sel)}`);
  return items.join('&');
}

// The levels that the page shows: the first one is not there when the App in
// the root folder has its picture (07b, D1085).
function shownLevels(data) {
  const home = data.levels.find((level) => level.open === data.homeOpen);
  return home.path.length > 1 || data.homeOpen === null ? data.levels : data.levels.filter((level) => level.open !== null);
}

// Records each problem of 12g 1 and 2 on the page: an error of the script,
// a message of the console, a request to the network, and a violation of
// the content policy. Call before the first `goto`.
async function watch(page, file) {
  const problems = [];
  const own = fileUrl(file);
  page.on('pageerror', (error) => problems.push(`1: error of the script: ${error.message}`));
  page.on('console', (message) => problems.push(`1: console ${message.type()}: ${message.text()}`));
  page.on('request', (request) => {
    if (request.url().split('#')[0] !== own) problems.push(`2: request to ${request.url()}`);
  });
  await page.addInitScript(() => {
    document.addEventListener('securitypolicyviolation', (event) => {
      window.__violations = (window.__violations || []).concat(`${event.violatedDirective} ${event.blockedURI}`);
    });
  });
  return {
    problems,
    // The problems so far, with the violations of the policy in the page.
    async all() {
      const violations = await page.evaluate(() => window.__violations || []).catch(() => []);
      return problems.concat(violations.map((text) => `1: violation of the content policy: ${text}`));
    },
  };
}

// Opens a page file at the text after `#` (null: no `#`), with no motion.
async function open(page, file, hash = '') {
  await page.emulateMedia({ reducedMotion: 'reduce' });
  await page.goto(hash === null ? fileUrl(file) : `${fileUrl(file)}#${hash}`);
  await page.locator('#map .box').first().waitFor();
}

// Goes to a position by a new text after `#`, as a person who changes the
// address does, and waits for the drawing.
async function goTo(page, text) {
  await page.evaluate(async (next) => {
    const now = window.location.href.includes('#') ? window.location.href.split('#')[1] : null;
    if (now !== next) {
      const done = new Promise((resolve) => { window.addEventListener('hashchange', resolve, { once: true }); });
      window.location.hash = next;
      await done;
    }
    await new Promise((resolve) => { requestAnimationFrame(() => resolve()); });
  }, text);
  await pace(page);
}

// WebKit ignores a change of the address after about 100 changes in 10
// seconds, as Safari does. A person never goes that fast; a test that
// goes to many positions waits a little after each one in WebKit.
async function pace(page) {
  if (page.context().browser().browserType().name() === 'webkit') await page.waitForTimeout(110);
}

// Selects a box with the keyboard: the focus, then Enter (12f).
async function selectBox(page, part) {
  await page.locator(`#map .box[data-part="${part}"]`).focus();
  await page.keyboard.press('Enter');
}

// What the page shows: the view, the open part, the selected part, and
// the text after `#`.
function shown(page) {
  return page.evaluate(() => {
    const open = document.querySelector('#map .box.open-part');
    const sel = document.querySelector('#map .box.selected');
    return {
      view: document.querySelector('#views [aria-selected="true"]').dataset.view,
      open: open ? open.dataset.part : null,
      sel: sel ? sel.dataset.part : null,
      hash: window.location.href.includes('#') ? window.location.href.split('#')[1] : null,
      note: [...document.querySelectorAll('#note > *')].map((item) => item.textContent),
    };
  });
}

module.exports = { pages, secrets, fileUrl, snapshot, complete, snapshotText, encode, canonical, shownLevels, watch, open, goTo, pace, selectBox, shown };
