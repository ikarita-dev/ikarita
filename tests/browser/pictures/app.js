// The pictures of the guide: one public app on each page, so that a reader
// learns one app and not five. The app is laravelio/laravel.io (licence MIT)
// at one commit, from GitHub, so this script needs the network. For make.js.
//
// Each picture has two files: a cut of the window at 100 %, which a person
// can read in the text, and `-full`, the complete window, for a click.

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { ScratchRepo } = require('../support/repo');
const { serve, stop } = require('../support/serve');
const service = require('../support/service');

const SOURCE = 'https://github.com/laravelio/laravel.io.git';
// "Enforce thread locks on direct reply submissions": the last commit here,
// so a click on Change shows it, and its message has a reason.
const COMMIT = '7c834a795754da66705e5a29a822efd07dc875fe';
const CONTROLLERS = 'php-folder:app/Http/Controllers';
const TAG = 'php-file:app/Models/Tag.php';
const REPLY = 'php-file:app/Http/Controllers/ReplyController.php';
// The description that the page "What each part does" writes.
const WORDS = 'Saves and deletes the replies of the forum, and marks a reply as spam.';

const WINDOW = { width: 1440, height: 900 };
const WIDE = 760;
// The card is at the right: the cut has it and the boxes beside it.
const beside = (height, y = 80) => ({ x: WINDOW.width - WIDE, y, width: WIDE, height });

const PICTURES = [
  { file: 'app-map', since: 'HEAD~1', at: '', scale: 100, move: [CONTROLLERS, 433, 230], clip: { x: 0, y: 72, width: WIDE, height: 660 } },
  { file: 'app-change', since: 'HEAD~1', at: `view=change&commit=${COMMIT.slice(0, 10)}`, ready: '.card .to-check', scale: 90, move: [CONTROLLERS, 770, 250], clip: beside(690) },
  { file: 'app-way', since: 'HEAD~20', at: `follow=${encodeURIComponent('GET /forum/{thread}')}`, ready: '.card .way-steps', scale: 90, move: [CONTROLLERS, 770, 250], clip: beside(690, 50) },
  { file: 'app-changes', since: 'HEAD~20', at: 'view=change', ready: '.why-row', scale: 90, move: [CONTROLLERS, 770, 250], clip: beside(690) },
  { file: 'app-impact', since: 'HEAD~20', at: `view=impact&sel=${TAG}`, ready: '.card .to-check', scale: 100, move: [TAG, 780, 560], clip: beside(690) },
  { file: 'app-card', since: 'HEAD~20', at: `sel=${REPLY}`, card: true, described: true, height: 1080 },
];

function clone(scratch) {
  const repo = new ScratchRepo(scratch, 'app', 'laravel.io');
  const git = (...args) => {
    const done = spawnSync('git', ['-c', 'core.hooksPath=/dev/null', ...args], { cwd: repo.root, env: repo.env, encoding: 'utf8' });
    if (done.status !== 0) throw new Error(`git ${args[0]}: ${done.stderr}`);
  };
  git('fetch', '-q', SOURCE, COMMIT);
  git('checkout', '-q', '-B', 'main', COMMIT);
  return repo;
}

async function take(browser, server, one, { mapPage, openMap, moveTo, scaleTo, save }) {
  const page = await mapPage(browser, null, { ...WINDOW, height: one.height || WINDOW.height }, false);
  await openMap(page, `${server.url}#${one.at}`);
  if (one.ready) await page.locator(one.ready).first().waitFor();
  await page.waitForTimeout(600);
  if (!one.card) await save(browser, `${one.file}-full.webp`, await page.screenshot());
  if (one.scale) {
    await scaleTo(page, one.scale);
    await moveTo(page, ...one.move);
  }
  const clip = one.card ? await page.locator('section.card').boundingBox() : one.clip;
  await save(browser, `${one.file}.webp`, await page.screenshot({ clip }));
  await page.context().close();
}

// The map in the browser of a teammate: a real share to the local service.
async function shared(browser, scratch, repo, { mapPage, openMap, save }) {
  const folder = path.join(scratch, 'app-service');
  fs.mkdirSync(folder);
  const local = await service.startService(folder, {}, {}, (origin) => repo.run(['share', `view=impact&sel=${TAG}`, '--service', origin]).stdout);
  try {
    const link = local.tool.split('\n').find((line) => line.startsWith('http')).trim();
    const page = await mapPage(browser, local.origin, WINDOW, false);
    await openMap(page, link);
    await page.waitForTimeout(600);
    await save(browser, 'app-shared.webp', await page.screenshot());
    await page.context().close();
  } finally {
    await service.stop(local.child);
  }
}

async function appPictures(browser, scratch, tools) {
  const repo = clone(scratch);
  // The day when the description was written.
  repo.env.GIT_COMMITTER_DATE = '2026-12-27T09:00:00Z';
  const groups = new Map();
  for (const one of PICTURES) {
    const key = `${one.since} ${Boolean(one.described)}`;
    groups.set(key, [...(groups.get(key) || []), one]);
  }
  for (const group of [...groups.values()].sort((a, b) => Boolean(a[0].described) - Boolean(b[0].described))) {
    if (group[0].described) repo.run(['describe', REPLY.slice('php-file:'.length), WORDS, '--by', 'claude-code/claude-opus-5-6']);
    const server = await serve(repo, ['open', '--since', group[0].since]);
    try {
      for (const one of group) await take(browser, server, one, tools);
    } finally {
      await stop(server);
    }
  }
  await shared(browser, scratch, repo, tools);
}

module.exports = { appPictures };
