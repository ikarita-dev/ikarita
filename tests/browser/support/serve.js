// The local server of `open` for the tests of the page
// (23b): the command in a terminal, its address, and its end.

const { execFileSync, spawn } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const { NAME, BINARY } = require('./repo');

// The servers that run: a test that fails before its `stop` leaves one, so
// the end of the worker process ends them.
const running = new Set();
process.on('exit', () => running.forEach((child) => child.kill('SIGKILL')));

// The command in a terminal: the server and its address. `more` are more
// variables of its environment.
function serve(repo, args, more = {}) {
  const child = spawn(BINARY, args, {
    cwd: repo.root, env: { ...repo.env, [`${NAME.toUpperCase()}_TEST_TERMINAL`]: '1', ...more }, stdio: ['ignore', 'pipe', 'pipe'],
  });
  running.add(child);
  child.on('close', () => running.delete(child));
  return new Promise((resolve, reject) => {
    let text = '';
    child.stdout.on('data', (chunk) => {
      text += chunk;
      const found = /(http:\/\/127\.0\.0\.1:\d+\/\S*)\n/.exec(text);
      if (found) resolve({ child, url: found[1] });
    });
    child.on('exit', (code) => reject(new Error(`the server stopped (${code}): ${text}`)));
  });
}

const stop = (server) => new Promise((resolve) => {
  server.child.removeAllListeners('exit');
  server.child.on('exit', resolve);
  server.child.kill('SIGTERM');
});

// The command as an agent runs it (23c): it returns, and its server
// continues. A stand-in for the browser asks for the page one time. Gives the
// result and the end of the server.
function openForAgent(repo, args) {
  const bin = path.join(repo.folder, 'stand-in');
  fs.mkdirSync(bin, { recursive: true });
  for (const program of ['open', 'xdg-open']) {
    fs.writeFileSync(path.join(bin, program), '#!/bin/sh\n# A stand-in for the browser.\ncurl -s -L -o /dev/null "$1"\n', { mode: 0o755 });
  }
  const env = { ...repo.env, CI: '', PATH: `${bin}:${repo.env.PATH}`, [`${NAME.toUpperCase()}_TEST_QUIET_MS`]: '60000' };
  const text = execFileSync(BINARY, ['open', '--json', ...args], { cwd: repo.root, env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
  const result = JSON.parse(text).open;
  const alive = () => {
    try { return process.kill(result.server.pid, 0); } catch { return false; }
  };
  const end = async () => {
    if (alive()) process.kill(result.server.pid, 'SIGTERM');
    while (alive()) await new Promise((next) => { setTimeout(next, 20); });
  };
  return { result, end };
}

// Each error of the script and each violation of the content policy.
async function watch(page) {
  const problems = [];
  page.on('pageerror', (error) => problems.push(error.message));
  await page.addInitScript(() => document.addEventListener('securitypolicyviolation', (event) => {
    window.__violations = (window.__violations || []).concat(event.violatedDirective);
  }));
  return async () => problems.concat(await page.evaluate(() => window.__violations || []).catch(() => []));
}

module.exports = { openForAgent, serve, stop, watch };
