// The two starts of the share service (14c, "Tests"; 14e, "Tests"; 16b).
// A local stand-in for wrangler chooses a port, writes its ready line
// and serves the style only from the second request.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { stripVTControlCharacters } = require('node:util');
const { test, expect } = require('@playwright/test');
const { startWithShares, stop } = require('../support/service');

const WRANGLER = path.join(__dirname, '../support/wrangler-fixture.js');
const REQUESTS = '/site/site.css 503\n/site/site.css 200\n';

function logs(scratch) {
  return fs.readdirSync(scratch)
    .filter((name) => name.startsWith('wrangler-') && name.endsWith('.log'))
    .map((name) => stripVTControlCharacters(fs.readFileSync(path.join(scratch, name), 'utf8')));
}

function scratchAssets() {
  const scratch = fs.mkdtempSync(path.join(os.tmpdir(), 'service-start-'));
  const assets = path.join(scratch, 'assets');
  fs.mkdirSync(path.join(assets, 'v', '0.0.0-gone'), { recursive: true });
  return { scratch, assets };
}

test('the service chooses its ports at start and keeps its HTTP port and state at restart', async () => {
  const { scratch, assets } = scratchAssets();
  const read = (name) => fs.readFileSync(path.join(scratch, name), 'utf8');
  let service;
  try {
    service = await startWithShares(scratch, assets, {}, {}, async (origin) => ({
      origin,
      logs: logs(scratch),
      requests: read('requests-0.txt'),
    }), WRANGLER);
    const port = new URL(service.tool.origin).port;
    const args = (port, offset) => [
      'dev', '--config', path.join(scratch, 'wrangler.toml'), '--env', 'test', '--ip', '127.0.0.1',
      '--port', port, '--inspector-port', '0', '--persist-to', path.join(scratch, 'state'),
      '--var', `TEST_NOW_OFFSET:${offset}`,
    ];
    expect.soft(JSON.parse(read('args-0.json'))).toEqual(args('0', 0));
    expect.soft(JSON.parse(read('args-172800.json'))).toEqual(args(port, 172800));
    expect(service.origin).toBe(service.tool.origin);
    expect(Number(port)).toBeGreaterThan(0);
    expect(service.tool.logs).toHaveLength(1);
    expect(service.tool.logs[0]).toContain(`Ready on ${service.tool.origin}`);
    expect(service.tool.requests).toBe(REQUESTS);
    expect(read('requests-172800.txt')).toBe(REQUESTS);
    expect(read('state/offsets.txt')).toBe('0\n172800\n');
    expect(logs(scratch)).toHaveLength(2);
    for (const log of logs(scratch)) expect(log).toContain(`Ready on ${service.origin}`);
  } finally {
    if (service) await stop(service.child);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
});

for (const [failure, offset, error] of [
  ['exit', 0, /wrangler dev did not start: wrangler stopped \(17\):\nThe service stopped/],
  ['address', 0, /wrangler dev did not start: Address already in use:\nThe socket: Address already in use/],
  ['port', 172800, /wrangler dev did not start: wrangler chose port \d+, expected \d+:/],
]) {
  test(`the service stops at a start failure: ${failure}`, async () => {
    test.setTimeout(10_000);
    const { scratch, assets } = scratchAssets();
    fs.writeFileSync(path.join(scratch, 'failure'), failure);
    const start = async () => {
      const service = await startWithShares(scratch, assets, {}, {}, async () => null, WRANGLER);
      await stop(service.child);
    };
    try {
      await expect(start()).rejects.toThrow(error);
      const pid = Number(fs.readFileSync(path.join(scratch, `pid-${offset}.txt`), 'utf8'));
      expect(() => process.kill(pid, 0)).toThrow(/ESRCH/);
      expect(fs.existsSync(path.join(scratch, `wrangler-${offset}.log`))).toBe(true);
    } finally {
      fs.rmSync(scratch, { recursive: true, force: true });
    }
  });
}

test('the service stops at a spawn error', async () => {
  test.setTimeout(10_000);
  const { scratch, assets } = scratchAssets();
  const wrangler = path.join(scratch, 'not-executable');
  fs.writeFileSync(wrangler, '');
  try {
    await expect(startWithShares(scratch, assets, {}, {}, async () => null, wrangler))
      .rejects.toThrow(/wrangler dev did not start: spawn .* EACCES/);
    expect(fs.existsSync(path.join(scratch, 'wrangler-0.log'))).toBe(true);
  } finally {
    fs.rmSync(scratch, { recursive: true, force: true });
  }
});
