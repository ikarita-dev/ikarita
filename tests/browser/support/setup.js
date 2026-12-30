// The global setup of the tests of the page (16b, "The page"): the pages
// come from `open` of the release build of the same commit, on scratch
// copies of the examples, each with its `-before` example as the compared
// point. No page is committed.

const fs = require('node:fs');
const net = require('node:net');
const os = require('node:os');
const path = require('node:path');
const { NAME, BINARY, ScratchRepo } = require('./repo');
const { lockWithTool, lockPlain, plainOfPage } = require('./lock');
const { startService, stop, olderVersions } = require('./service');
const { hostileSnapshot } = require('./hostile');
const { folderPages } = require('./folders');
const { requestPages } = require('./request');
const { rustPages } = require('./rust');
const { smallestPages } = require('./smallest');
const { leavingPages } = require('./leaving');
const { laterPage } = require('./later');
const { referencePage } = require('./reference');
const { jsPages } = require('./js');
const { addressPages } = require('./addresses');
const { formatOne, snapshotThree, snapshotFour, snapshotFive, snapshotSix, snapshotSeven, snapshotSevenBinary, snapshotSevenFormatFive, snapshotEight, snapshotNine, snapshotTen, snapshotTwelve, snapshotThirteen, snapshotFourteen, snapshotFifteen, snapshotSixteen, snapshotSeventeen, snapshotEighteen, snapshotNineteen, snapshotTwenty, snapshotTwentyOne, olderForm } = require('./older');

// The remote of the repository of the privacy tests (14a, "Tests", 1): its
// strings must never be in a page.
const SECRET_REMOTE = 'https://user:secret@example.invalid/x.git';
const GITHUB_REMOTE = 'git@github.com:example-org/example-shop.git';

// An untracked file that the map does not name (14a, "What a snapshot
// must never hold", 7): its name must never be in a page.
const UNTRACKED = 'hr/salary-of-a-person.xlsx';

// The version of the committed map of the pages of an older map (D497).
const OLDER_MAP = '0.1.0-alpha.13';

// The position of the page with a start position (12f, "Home and the
// start").
const START = 'view=change&open=crate:shop-api';

function out(scratch, name) {
  return path.join(scratch, 'pages', name);
}

// A page of the mode `local`: `open` with `CI=true` opens no browser and
// prints the path of the page in its cache folder; the page is copied to
// `file`.
function localPage(repo, args, file) {
  const ran = repo.run(args);
  const printed = `${ran.stdout}\n${ran.stderr}`.split('\n').find((line) => line.trim().endsWith('.html'));
  if (!printed) throw new Error(`${NAME} open printed no page: ${ran.stdout}${ran.stderr}`);
  fs.copyFileSync(printed.trim(), file);
  return file;
}

// A port of localhost where nothing listens.
function closedPort() {
  return new Promise((resolve, reject) => {
    const server = net.createServer();
    server.once('error', reject);
    server.listen(0, '127.0.0.1', () => {
      const { port } = server.address();
      server.close(() => resolve(port));
    });
  });
}

module.exports = async function setup() {
  if (!fs.existsSync(BINARY)) {
    throw new Error(`No release build of ${NAME} at ${BINARY}. Run "cargo build --release --locked" at the root first.`);
  }
  const scratch = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'page-tests-')));
  fs.mkdirSync(path.join(scratch, 'pages'));
  fs.mkdirSync(path.join(scratch, 'service'));
  const pages = {};

  const shop = ScratchRepo.withComparedPoint(scratch, 'shop', 'example-shop');
  shop.git(['remote', 'add', 'origin', SECRET_REMOTE]);
  pages.shop = out(scratch, 'shop.html');
  shop.run(['open', '--out', pages.shop, '--since', 'HEAD~1']);
  pages.shopStart = out(scratch, 'shop-start.html');
  shop.run(['open', '--out', pages.shopStart, '--since', 'HEAD~1', START]);

  const fleet = ScratchRepo.withComparedPoint(scratch, 'fleet', 'example-fleet');
  pages.fleet = out(scratch, 'fleet.html');
  fleet.run(['open', '--out', pages.fleet, '--since', 'HEAD~1']);
  // The fixed page that the speed test compares it with (D712).
  pages.reference = out(scratch, 'reference.html');
  fs.writeFileSync(pages.reference, referencePage());
  // The snapshot of example-fleet, locked by the lock of the tool (14d,
  // "Tests", 3).
  const fleetLocked = lockWithTool(pages.fleet, scratch);

  // A remote of GitHub, and a branch of `origin` that contains HEAD: the
  // places in the code are links (12e, "A place in the code").
  const github = ScratchRepo.withComparedPoint(scratch, 'github', 'example-shop');
  github.git(['remote', 'add', 'origin', GITHUB_REMOTE]);
  github.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
  pages.shopGithub = out(scratch, 'shop-github.html');
  github.run(['open', '--out', pages.shopGithub, '--since', 'HEAD~1']);

  // An untracked file that the map does not name, next to a changed file
  // that it names (12e, step 5).
  const untracked = ScratchRepo.withComparedPoint(scratch, 'untracked', 'example-shop');
  fs.mkdirSync(path.join(untracked.root, path.dirname(UNTRACKED)), { recursive: true });
  fs.writeFileSync(path.join(untracked.root, UNTRACKED), 'x\n');
  fs.appendFileSync(path.join(untracked.root, 'crates/shop-core/src/money.rs'), '// changed\n');
  pages.shopUntracked = out(scratch, 'shop-untracked.html');
  untracked.run(['open', '--out', pages.shopUntracked, '--since', 'HEAD~1']);

  // The page of the mode `local`, with the default share service.
  const local = ScratchRepo.withComparedPoint(scratch, 'local', 'example-shop');
  pages.shopLocal = localPage(local, ['open'], out(scratch, 'shop-local.html'));

  // A committed map that an older release made (D497): a release build
  // gives the pages of `open` its version, for the legend.
  const olderMap = ScratchRepo.ofExample(scratch, 'older-map', 'example-shop');
  olderMap.env[`${NAME.toUpperCase()}_TEST_RELEASE_BUILD`] = '1';
  olderMap.run(['map']);
  const readme = path.join(olderMap.root, 'docs', NAME, 'README.md');
  const key = new RegExp(`x-${NAME}-version: "[^"]*"`);
  fs.writeFileSync(readme, fs.readFileSync(readme, 'utf8').replace(key, `x-${NAME}-version: "${OLDER_MAP}"`));
  olderMap.commitAll();
  pages.olderMap = out(scratch, 'older-map.html');
  olderMap.run(['open', '--out', pages.olderMap]);
  pages.olderMapLocal = localPage(olderMap, ['open'], out(scratch, 'older-map-local.html'));

  // Files with a syntax error: limits of the map at a place in the code,
  // each on the card of its part (12e, "Not looked for here"; D186).
  pages.limits = out(scratch, 'limits.html');
  ScratchRepo.ofExample(scratch, 'limits', 'rust-syntax-error').run(['open', '--out', pages.limits]);

  // The list "Parts" (12d, D750): a crate in the root folder with crates
  // in `crates/`, Go modules with nested packages, and a PHP app.
  Object.assign(pages, folderPages(scratch, out, localPage));
  // The picture of a request, in the first picture of an App (33a).
  Object.assign(pages, requestPages(scratch, out));
  Object.assign(pages, rustPages(scratch, out));
  // The smallest app of each language.
  Object.assign(pages, smallestPages(scratch, out, localPage));
  Object.assign(pages, leavingPages(scratch, out, localPage));

  // The pages of the TypeScript and JavaScript reader (19a to 19e).
  Object.assign(pages, jsPages(scratch, out));

  // The outside services, the databases and the jobs (21a to 21d).
  pages.services = out(scratch, 'services.html');
  ScratchRepo.ofExample(scratch, 'services', 'services-catalog').run(['open', '--out', pages.services]);
  // A Rails app that uses a service through a gem and an npm package (D442).
  pages.railsServices = out(scratch, 'rails-services.html');
  ScratchRepo.ofExample(scratch, 'rails-services', 'ruby-rails-esbuild').run(['open', '--out', pages.railsServices]);
  // The routes, the views and the associations of a Rails app (27e).
  pages.railsRoutes = out(scratch, 'rails-routes.html');
  ScratchRepo.ofExample(scratch, 'rails-routes', 'ruby-rails-routes').run(['open', '--out', pages.railsRoutes]);
  // An app whose requests the map does not follow yet (D938).
  pages.notFollowed = out(scratch, 'not-followed.html');
  ScratchRepo.ofExample(scratch, 'not-followed', 'python-flask-notes').run(['open', '--out', pages.notFollowed]);
  // The content folders and the static folders (28a): one website with
  // both, on a remote of GitHub, and the cases with a compared point.
  const content = ScratchRepo.ofExample(scratch, 'content', 'content-next');
  content.git(['remote', 'add', 'origin', GITHUB_REMOTE]);
  content.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
  pages.content = out(scratch, 'content.html');
  content.run(['open', '--out', pages.content]);
  content.git(['rm', '-r', '-q', '--cached', 'content']);
  content.git(['commit', '-q', '--no-verify', '-m', 'test']);
  content.git(['update-ref', 'refs/remotes/origin/main', 'HEAD']);
  pages.contentNotCommitted = out(scratch, 'content-not-committed.html');
  localPage(content, ['open'], pages.contentNotCommitted);
  pages.contentCases = out(scratch, 'content-cases.html');
  ScratchRepo.withComparedPoint(scratch, 'content-cases', 'content-cases').run(['open', '--out', pages.contentCases, '--since', 'HEAD~1']);
  pages.jobs = out(scratch, 'jobs.html');
  ScratchRepo.ofExample(scratch, 'jobs', 'jobs-wrangler').run(['open', '--out', pages.jobs]);

  // The addresses, the website line and the pages of frameworks (22a to
  // 22d), and the section `Used for` (D322).
  Object.assign(pages, addressPages(scratch, out));

  // A map with the five roles, of a language that the tool does not read.
  pages.later = laterPage(out(scratch, 'later.html'));

  // The share service with the shares of the tests of the shared page
  // (14e, "Tests").
  const fleetPlain = fs.readFileSync(fleetLocked.plain, 'utf8');
  const locks = {
    fleet: fleetLocked,
    hostile: lockPlain(hostileSnapshot(fleetPlain), scratch, 'hostile'),
    older: lockPlain(formatOne(snapshotTwenty()), scratch, 'older'),
    'older-three': lockPlain(snapshotThree(), scratch, 'older-three'),
    'older-four': lockPlain(snapshotFour(), scratch, 'older-four'),
    'older-five': lockPlain(snapshotFive(), scratch, 'older-five'),
    'older-six': lockPlain(snapshotSix(), scratch, 'older-six'),
    'older-seven': lockPlain(snapshotSeven(), scratch, 'older-seven'),
    'older-seven-binary': lockPlain(snapshotSevenBinary(), scratch, 'older-seven-binary'),
    'older-seven-five': lockPlain(snapshotSevenFormatFive(), scratch, 'older-seven-five'),
    'older-eight': lockPlain(snapshotEight(), scratch, 'older-eight'),
    'older-nine': lockPlain(snapshotNine(), scratch, 'older-nine'),
    'older-ten': lockPlain(snapshotTen(), scratch, 'older-ten'),
    'older-twelve': lockPlain(snapshotTwelve(), scratch, 'older-twelve'),
    'older-thirteen': lockPlain(snapshotThirteen(), scratch, 'older-thirteen'),
    'older-fourteen': lockPlain(snapshotFourteen(), scratch, 'older-fourteen'),
    'older-fifteen': lockPlain(snapshotFifteen(), scratch, 'older-fifteen'),
    'older-sixteen': lockPlain(snapshotSixteen(), scratch, 'older-sixteen'),
    'older-seventeen': lockPlain(snapshotSeventeen(), scratch, 'older-seventeen'),
    'older-eighteen': lockPlain(snapshotEighteen(), scratch, 'older-eighteen'),
    'older-nineteen': lockPlain(snapshotNineteen(), scratch, 'older-nineteen'),
    'older-twenty': lockPlain(snapshotTwenty(), scratch, 'older-twenty'),
    'older-twenty-one': lockPlain(snapshotTwentyOne(), scratch, 'older-twenty-one'),
    'map-older': lockPlain(plainOfPage(pages.olderMap), scratch, 'map-older'),
    smallest: lockPlain(plainOfPage(pages['smallest-rust-table']), scratch, 'smallest'),
    github: lockPlain(plainOfPage(pages.shopGithub), scratch, 'github'),
    unknown: lockPlain(`${JSON.stringify({ ...JSON.parse(fleetPlain), snapshot: 99 })}\n`, scratch, 'unknown'),
  };
  const service = await startService(path.join(scratch, 'service'), locks, {
    fleet: { lock: 'fleet', version: 'this', days: 30 },
    hostile: { lock: 'hostile', version: 'this', days: 30 },
    'map-older': { lock: 'map-older', version: 'this', days: 30 },
    smallest: { lock: 'smallest', version: 'this', days: 30 },
    github: { lock: 'github', version: 'this', days: 30 },
    unknown: { lock: 'unknown', version: 'this', days: 30 },
    ...Object.fromEntries(olderVersions().map((version) => [`older-${version}`, { lock: olderForm(version), version, days: 30 }])),
    'expired-chromium': { lock: 'fleet', version: 'this', days: 1 },
    'expired-firefox': { lock: 'fleet', version: 'this', days: 1 },
    'expired-webkit': { lock: 'fleet', version: 'this', days: 1 },
    gone: { lock: 'fleet', version: 'gone', days: 30 },
  }, async (origin) => {
    // `share` of the tool (14c, "Tests", 1): its printed link opens at its
    // position, with the dates of the answer.
    const snapshot = JSON.parse(fs.readFileSync(fleetLocked.plain, 'utf8'));
    const position = `view=impact&open=${snapshot.levels.find((level) => level.open !== null).open}`;
    const text = fleet.run(['share', position, '--since', 'HEAD~1', '--service', origin]).stdout;
    const json = JSON.parse(fleet.run(['share', position, '--since', 'HEAD~1', '--service', origin, '--json']).stdout).share;
    return { text, json, position };
  });
  process.env.PAGE_TESTS_SERVICE = JSON.stringify({ origin: service.origin, shares: service.shares, tool: service.tool, assets: service.assets });

  // The pages of the mode `local` whose button `Share` sends to the local
  // service, and to a port where nothing listens (D192).
  pages.shopSend = localPage(local, ['open', '--service', service.origin], out(scratch, 'shop-send.html'));
  const closed = `http://127.0.0.1:${await closedPort()}`;
  pages.shopDown = localPage(local, ['open', '--service', closed], out(scratch, 'shop-down.html'));
  process.env.PAGE_TESTS_CLOSED = closed;

  process.env.PAGE_TESTS_SCRATCH = scratch;
  process.env.PAGE_TESTS_PAGES = JSON.stringify(pages);
  process.env.PAGE_TESTS_LOCKED = JSON.stringify(fleetLocked);
  process.env.PAGE_TESTS_SECRETS = JSON.stringify({
    scratch,
    remote: SECRET_REMOTE,
    untracked: UNTRACKED,
    start: START,
    olderMap: OLDER_MAP,
  });
  return async () => {
    await stop(service.child);
    fs.rmSync(scratch, { recursive: true, force: true });
  };
};
