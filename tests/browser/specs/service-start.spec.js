// The start of the share service of the tests (16b): wrangler takes each
// port itself, and a start that failed says so at once. A small program
// is in the place of wrangler, so these tests need no browser.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { start, stop } = require('../support/service');

// It writes its arguments, takes the port as wrangler does and says it.
const SERVES = `
fs.appendFileSync('args.txt', process.argv.slice(2).join(' ') + '\\n');
const server = require('node:http').createServer((request, response) => response.end());
server.listen(Number(value('--port')), '127.0.0.1', () => console.log('Ready on http://127.0.0.1:' + server.address().port));`;
const STANDS_STILL = "console.error('Address already in use'); setInterval(() => {}, 1000);";

function wrangler(text) {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'service-start-'));
  const program = path.join(scratch, 'wrangler');
  fs.writeFileSync(program, `#!/usr/bin/env node
const fs = require('node:fs');
const value = (name) => process.argv[process.argv.indexOf(name) + 1];
${text}\n`, { mode: 0o755 });
  const run = (offset, samePort) => start(scratch, path.join(scratch, 'wrangler.toml'), 'state', offset, samePort, program);
  return { scratch, run };
}

test('wrangler takes each port itself, and the second start has the port of the first one', async () => {
  const { scratch, run } = wrangler(SERVES);
  const first = await run(0);
  await stop(first.child);
  const port = Number(new URL(first.origin).port);
  const second = await run(172800, port);
  await stop(second.child);
  expect(second.origin).toBe(first.origin);
  const ports = fs.readFileSync(path.join(scratch, 'args.txt'), 'utf8').trim().split('\n').map((line) => /--port \d+ --inspector-port \d+/.exec(line)[0]);
  expect(ports).toEqual(['--port 0 --inspector-port 0', `--port ${port} --inspector-port 0`]);
});

for (const [name, text, why] of [
  ['a socket is in use', STANDS_STILL, /did not start: a socket is in use:\nAddress already in use/],
  ['wrangler stops', "console.error('no account'); process.exit(3);", /did not start: wrangler stopped \(3\):\nno account/],
]) {
  test(`a start fails at once with the log: ${name}`, async () => {
    test.setTimeout(20_000);
    await expect(wrangler(text).run(0)).rejects.toThrow(why);
  });
}
