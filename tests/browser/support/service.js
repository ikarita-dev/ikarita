// The share service of the tests of the shared page (14e, "Tests"; 16b):
// `wrangler dev` in local mode, with a local bucket, on a free port of
// localhost. The global setup builds the Worker, makes the assets with
// `cargo xtask view <version> --out <folder>`, stores the shares of the
// tests with the time offset 0 (also the shares that `share` of the tool
// sends, 14c "Tests", 1), then starts the service again two days later on
// the same port, so that the links that `share` printed still open, a
// share of one day has stopped, and a share of a version whose view was
// removed gives the page `service-error`.

const fs = require('node:fs');
const path = require('node:path');
const { stripVTControlCharacters } = require('node:util');
const { spawn, spawnSync } = require('node:child_process');
const { NAME, ROOT } = require('./repo');

const SERVICE = path.join(ROOT, 'share-service');
const WRANGLER = path.join(SERVICE, 'node_modules', '.bin', 'wrangler');
// The version of this build: the view that `cargo xtask view` makes.
const VERSION = /\[workspace\.package\][^[]*?\nversion = "([^"]+)"/.exec(fs.readFileSync(path.join(ROOT, 'Cargo.toml'), 'utf8'))[1];
// A version whose view the setup removes after its share is stored.
const GONE_VERSION = '0.0.0-gone';
// The time of the service while the tests run: two days later.
const OFFSET = 2 * 86400;
const DELETE_HASH = 'ea866a757e4c38babfa8127cbe9a409d3e1f93a00ff1488ff735fcf917afffd0';
const HEADER = NAME[0].toUpperCase() + NAME.slice(1);

function run(program, args, cwd) {
  const ran = spawnSync(program, args, { cwd, encoding: 'utf8' });
  if (ran.status !== 0) throw new Error(`${program} ${args.join(' ')} failed: ${ran.error || ''}${ran.stdout}${ran.stderr}`);
}

// The `wrangler.toml` of the service with the built Worker, the assets of
// the tests and no build command (the same three changes as tests/share),
// and a limit of 1000 `POST` a minute for one sender: the button `Share`
// of the three browsers sends from one address of localhost, and the
// limit of 5 is tested in tests/share.
function testConfig(assets) {
  const lines = [];
  let inBuild = false;
  let postLimit = false;
  for (const line of fs.readFileSync(path.join(SERVICE, 'wrangler.toml'), 'utf8').split('\n')) {
    if (line.startsWith('[')) inBuild = line === '[build]';
    if (inBuild) continue;
    if (line.startsWith('name = ')) postLimit = line === 'name = "POST_LIMIT"';
    if (line.startsWith('main = ')) lines.push(`main = ${JSON.stringify(path.join(SERVICE, 'build', 'worker', 'shim.mjs'))}`);
    else if (line.startsWith('directory = ')) lines.push(`directory = ${JSON.stringify(assets)}`);
    else if (postLimit && line.startsWith('simple = ')) lines.push('simple = { limit = 1000, period = 60 }');
    else lines.push(line);
  }
  return lines.join('\n');
}

// The port in the complete ready line of the log of wrangler.
function readyPort(log) {
  const ready = /(?:^|\n)(?:\[wrangler(?:-ProxyWorker)?:info\] )?Ready on http:\/\/127\.0\.0\.1:(\d+)\r?\n/
    .exec(stripVTControlCharacters(log));
  if (!ready) return null;
  const port = Number(ready[1]);
  if (port < 1 || port > 65535) throw new Error('Invalid port in the ready line');
  return port;
}

// The service must serve the style of the site at its own address.
async function cssReady(origin, until) {
  try {
    const answer = await fetch(`${origin}/site/site.css`, {
      redirect: 'manual',
      signal: AbortSignal.timeout(Math.min(1000, Math.max(1, until - Date.now()))),
    });
    await answer.arrayBuffer();
    return answer.status === 200;
  } catch (error) {
    return false;
  }
}

// Waits for the ready line and the style. A stopped process, a socket in
// use or a different port at the second start fails at once.
async function waitReady(child, logFile, samePort) {
  let spawnError = null;
  child.once('error', (error) => { spawnError = error; });
  function currentPort() {
    if (spawnError) throw spawnError;
    const log = fs.readFileSync(logFile, 'utf8');
    if (log.includes('Address already in use')) throw new Error('Address already in use');
    if (child.exitCode !== null || child.signalCode !== null) {
      throw new Error(`wrangler stopped (${child.exitCode ?? child.signalCode})`);
    }
    const port = readyPort(log);
    if (samePort !== null && port !== null && port !== samePort) {
      throw new Error(`wrangler chose port ${port}, expected ${samePort}`);
    }
    return port;
  }

  const until = Date.now() + 90_000;
  while (Date.now() < until) {
    const port = currentPort();
    if (port !== null) {
      const origin = `http://127.0.0.1:${port}`;
      if (await cssReady(origin, until)) {
        if (currentPort() !== port) throw new Error('The ready port changed');
        return origin;
      }
    }
    await new Promise((resolve) => { setTimeout(resolve, Math.min(200, Math.max(0, until - Date.now()))); });
  }
  throw new Error('Not ready in 90 s');
}

// Starts wrangler on a port that it chooses, or on the port of its first
// start. Each start has its own log.
async function start(wrangler, scratch, config, state, offset, samePort = null) {
  if (!fs.existsSync(wrangler)) throw new Error(`No wrangler at ${wrangler}. Run "npm ci" in share-service/ first.`);
  const logFile = path.join(scratch, `wrangler-${offset}.log`);
  const log = fs.openSync(logFile, 'w');
  let child;
  try {
    try {
      child = spawn(wrangler, ['dev', '--config', config, '--env', 'test', '--ip', '127.0.0.1',
        '--port', String(samePort ?? 0), '--inspector-port', '0', '--persist-to', state,
        '--var', `TEST_NOW_OFFSET:${offset}`], {
        cwd: path.dirname(config),
        detached: true,
        stdio: ['ignore', log, log],
        env: { ...process.env, WRANGLER_SEND_METRICS: 'false', WRANGLER_HIDE_BANNER: 'true', CI: 'true' },
      });
    } finally {
      fs.closeSync(log);
    }
    const origin = await waitReady(child, logFile, samePort);
    return { child, origin };
  } catch (error) {
    if (child) await stop(child);
    throw new Error(`wrangler dev did not start: ${error.message}:\n${fs.readFileSync(logFile, 'utf8')}`);
  }
}

// Stops wrangler and its workerd: the whole process group.
async function stop(child) {
  if (!child.pid) return;
  const exited = new Promise((resolve) => {
    if (child.exitCode !== null || child.signalCode !== null) resolve();
    else child.once('exit', resolve);
  });
  try {
    process.kill(-child.pid, 'SIGTERM');
  } catch (error) {
    if (error.code !== 'ESRCH') throw error;
  }
  const late = setTimeout(() => {
    try { process.kill(-child.pid, 'SIGKILL'); } catch (error) { /* gone */ }
  }, 10_000);
  try {
    await exited;
  } finally {
    clearTimeout(late);
  }
}

let sender = 0;

// Stores locked bytes as a share; gives the answer of the service.
async function store(origin, lockedFile, version, days) {
  sender += 1;
  const answer = await fetch(`${origin}/api/v1/shares`, {
    method: 'POST',
    headers: {
      'CF-Connecting-IP': `10.9.0.${sender}`,
      [`${HEADER}-Version`]: version,
      [`${HEADER}-Days`]: String(days),
      [`${HEADER}-Delete-Hash`]: DELETE_HASH,
    },
    body: fs.readFileSync(lockedFile),
  });
  const body = await answer.json();
  if (answer.status !== 201) throw new Error(`the share was refused: ${JSON.stringify(body)}`);
  return body;
}

// The versions of the views that the service keeps forever (D84): a share of
// an older version opens with the view of its version.
const VIEWS = path.join(SERVICE, 'assets', 'v');
function olderVersions() {
  return fs.readdirSync(VIEWS).filter((version) => version !== VERSION).sort();
}

// Builds and starts the service with the shares of the tests. `locks`
// names each locked snapshot ({ locked, key }); `plan` gives, for each
// share, its lock, version and days. `withTool` runs `share` of the tool
// against the first service (its origin is the argument); its result is
// `tool`.
async function startService(scratch, locks, plan, withTool) {
  run('worker-build', ['--release'], SERVICE);
  const assets = path.join(scratch, 'assets');
  run('cargo', ['run', '--locked', '-q', '--package', 'xtask', '--', 'view', VERSION, '--out', assets], ROOT);
  fs.cpSync(path.join(assets, 'v', VERSION), path.join(assets, 'v', GONE_VERSION), { recursive: true });
  for (const version of olderVersions()) {
    fs.cpSync(path.join(VIEWS, version), path.join(assets, 'v', version), { recursive: true });
  }
  return startWithShares(scratch, assets, locks, plan, withTool);
}

// Starts the service with the prepared assets, stores the shares, and
// starts it again on the same port with the time offset of the tests.
async function startWithShares(scratch, assets, locks, plan, withTool, wrangler = WRANGLER) {
  const config = path.join(scratch, 'wrangler.toml');
  fs.writeFileSync(config, testConfig(assets));
  const state = path.join(scratch, 'state');
  fs.mkdirSync(state);
  const first = await start(wrangler, scratch, config, state, 0);
  const shares = {};
  let tool = null;
  try {
    for (const [name, { lock, version, days }] of Object.entries(plan)) {
      const answer = await store(first.origin, locks[lock].locked, { gone: GONE_VERSION, this: VERSION }[version] || version, days);
      shares[name] = { id: answer.id, key: locks[lock].key, expires: answer.expires, plain: locks[lock].plain };
    }
    tool = await withTool(first.origin);
  } finally {
    await stop(first.child);
  }
  fs.rmSync(path.join(assets, 'v', GONE_VERSION), { recursive: true });
  const later = await start(wrangler, scratch, config, state, OFFSET, Number(new URL(first.origin).port));
  return { child: later.child, origin: later.origin, shares, assets, tool };
}

module.exports = { startService, startWithShares, stop, olderVersions, VERSION };
