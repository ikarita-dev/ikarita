// The files of the tests of the lock (14d, "Tests"): the test page of the
// lock of the view crate, the one test vector of the share crate, and a
// snapshot of `example-fleet` that the lock of the tool locked.

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { NAME, ROOT } = require('./repo');
const { pathToFileURL } = require('node:url');

const TEST_PAGE = path.join(ROOT, 'crates', 'view', 'test-page', 'lock.html');
const VECTOR = path.join(ROOT, 'crates', 'share', 'testdata', 'lock-vector.json');

function testPageUrl() {
  return pathToFileURL(TEST_PAGE).href;
}

function vector() {
  return JSON.parse(fs.readFileSync(VECTOR, 'utf8'));
}

function hexBytes(hex) {
  return Buffer.from(hex, 'hex');
}

// The snapshot of a page file as the tool makes it (14a, "The encoding"):
// the data block writes each `<` as `<` and has no LF at the end
// (12a), so this undoes both.
function plainOfPage(file) {
  const page = fs.readFileSync(file, 'utf8');
  const start = page.indexOf('-data">') + '-data">'.length;
  return `${page.slice(start, page.indexOf('</script>', start)).replaceAll('\\u003c', '<')}\n`;
}

// Locks a plain text with the lock of the tool (the share crate with its
// feature `lock`, through its example `lock`). Gives the files of the
// plain text and of the locked bytes, and the key text.
function lockPlain(text, scratch, name) {
  const plain = path.join(scratch, `${name}-plain.json`);
  const locked = path.join(scratch, `${name}-locked.bin`);
  fs.writeFileSync(plain, text);
  const ran = spawnSync('cargo', ['run', '--locked', '-q', '--package', `${NAME}-share`, '--features', 'lock',
    '--example', 'lock', '--', locked], {
    cwd: ROOT, input: fs.readFileSync(plain), encoding: 'utf8', stdio: ['pipe', 'pipe', 'pipe'],
  });
  if (ran.status !== 0) throw new Error(`the lock of the tool failed: ${ran.stderr}`);
  return { plain, locked, key: ran.stdout.trim() };
}

// Locks the snapshot of a page with the lock of the tool.
function lockWithTool(page, scratch) {
  return lockPlain(plainOfPage(page), scratch, 'lock');
}

// The plain text of locked bytes, with the unlock of the tool (the share
// crate with its feature `lock`, through its example `unlock`).
function unlockWithTool(file, keyText) {
  const ran = spawnSync('cargo', ['run', '--locked', '-q', '--package', `${NAME}-share`, '--features', 'lock',
    '--example', 'unlock', '--', file, keyText], { cwd: ROOT, encoding: 'utf8', maxBuffer: 64 * 1024 * 1024 });
  if (ran.status !== 0) throw new Error(`the unlock of the tool failed: ${ran.stderr}`);
  return ran.stdout;
}

// The snapshot of example-fleet that the global setup locked.
function fleetLocked() {
  return JSON.parse(process.env.PAGE_TESTS_LOCKED);
}

module.exports = { testPageUrl, vector, hexBytes, plainOfPage, lockPlain, lockWithTool, unlockWithTool, fleetLocked };
