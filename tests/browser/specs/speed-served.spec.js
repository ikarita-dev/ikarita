// The speed of the page that the local server sends (12g, "The size and the
// speed"; 23b), in Chromium. The page of a file does not show the work of
// the server: a person once waited 0.6 seconds for it, and no test failed.
//
// Both limits compare with fixed work on the same machine, loaded in turn,
// and not with the clock (D712): a slow runner changes both.

const { execFileSync, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { test, expect } = require('@playwright/test');
const { pages, fileUrl } = require('../support/page');
const { ScratchRepo } = require('../support/repo');
const { serve, stop } = require('../support/serve');
const { LIMIT, firstPicture, median, listed, newLoads } = require('../support/speed');

const COMPARED = 9;

// The reference page on the normal machine, in ms: a quarter of its time
// with the CPU 4 times slower (`speed.spec.js`).
const REFERENCE = 65;

// The first byte takes less than this part of the calls of git that open a
// repository. One call is about a quarter; the opening itself is over 1.
const PART = 0.65;

// Nobody waits for a first byte that is this fast, in ms: on Linux, git starts
// so fast that the rest of the answer counts more than the calls.
const FAST = 20;

test.skip(({ browserName }) => browserName !== 'chromium', 'The speed is measured with Chromium (12g).');
test.use({ offline: false });

// The time of the calls of git that open the repository.
function openingTime(repo) {
  const start = performance.now();
  for (const args of [['version'], ['rev-parse', '--show-toplevel'], ['ls-files', '-z', '--cached', '--others', '--exclude-standard']]) {
    execFileSync('git', args, { cwd: repo.root, env: repo.env });
  }
  // It exits 1: git ignores no path.
  spawnSync('git', ['check-ignore', '--', 'a'], { cwd: repo.root, env: repo.env });
  return performance.now() - start;
}

test('the served page of example-fleet shows in less than 300 ms, and its server does not open the repository', async ({ context }) => {
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'speed-')));
  const repo = ScratchRepo.withComparedPoint(scratch, 'fleet', 'example-fleet');
  const server = await serve(repo, ['open', '--since', 'HEAD~1']);
  const [served, references, openings] = [[], [], []];
  try {
    // The first load of a server and of a browser is a warm-up.
    await firstPicture(context, server.url);
    for (let run = 0; run < COMPARED; run += 1) {
      const load = async () => served.push(await firstPicture(context, server.url));
      const reference = async () => references.push(await firstPicture(context, `${fileUrl(pages().reference)}#`));
      for (const act of run % 2 === 0 ? [load, reference] : [reference, load]) await act();
      openings.push(openingTime(repo));
    }
  } finally {
    await stop(server);
    fs.rmSync(scratch, { recursive: true, force: true });
  }
  newLoads([...served, ...references]);
  const [bytes, wholes] = ['firstByte', 'whole'].map((key) => served.map((run) => run[key]));
  const files = references.map((run) => run.time);
  const picture = median(wholes.map((time, run) => time / files[run])) * REFERENCE;
  const part = median(bytes.map((time, run) => time / openings[run]));
  console.log(`served page: first byte ${median(bytes).toFixed(1)} ms, first picture ${median(wholes).toFixed(1)} ms; reference page ${median(files).toFixed(1)} ms, calls that open the repository ${median(openings).toFixed(1)} ms`);
  console.log(`served page on the normal machine: ${picture.toFixed(0)} ms; first byte: ${part.toFixed(2)} of the opening`);
  expect(picture, `the pictures took ${listed(wholes)} ms, the reference page ${listed(files)} ms`).toBeLessThan(LIMIT);
  expect(median(bytes) < FAST || part < PART, `the first bytes took ${listed(bytes)} ms, the calls ${listed(openings)} ms`).toBe(true);
});
