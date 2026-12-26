// The maps and the pictures of the page Examples: known public projects,
// each at one commit from GitHub, so this script needs the network. For
// make.js. It runs nothing of a project: it only fetches the files.
//
// For each project it writes share-service/site/examples/<name>.json, the
// snapshot of `open --out`, and site/img/project-<name>.webp, the map as
// the page opens it. The view of the version that made the maps shows
// them for ever: after a run, set PROJECTS_VERSION (xtask/src/site/
// projects.rs) to this version, and the commits and dates of the page.

const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');
const { pathToFileURL } = require('node:url');
const { NAME, ScratchRepo } = require('../support/repo');
const { drawn } = require('./home');

// `at`: the place where the page opens the map.
const PROJECTS = [
  { name: 'miniflux', folder: 'miniflux', source: 'miniflux/v2', commit: 'a3a5bf320781422e50050c63875fe506bdb3344e', at: '' },
  { name: 'once-campfire', folder: 'once-campfire', source: 'basecamp/once-campfire', commit: '65bcfa81d577617249c24fb7c4edb8bfc7e12c3f', at: '' },
  { name: 'laravel-io', folder: 'laravel.io', source: 'laravelio/laravel.io', commit: '7c834a795754da66705e5a29a822efd07dc875fe', at: '' },
  { name: 'saas-starter', folder: 'saas-starter', source: 'nextjs/saas-starter', commit: '6e33e58b1e553a41fe22e6b941a7229a002de361', at: '' },
  { name: 'docs-rs', folder: 'docs.rs', source: 'rust-lang/docs.rs', commit: 'e251aaca2239b6eae9900fdf7fadce94aea59e55', at: 'open=crate:docs_rs_web' },
];
// The commit that the view Change compares with.
const SINCE = 'HEAD~10';
const EDGE = 14;

function clone(scratch, { name, folder, source, commit }) {
  const repo = new ScratchRepo(scratch, name, folder);
  const git = (...args) => {
    const done = spawnSync('git', ['-c', 'core.hooksPath=/dev/null', ...args], { cwd: repo.root, env: repo.env, encoding: 'utf8' });
    if (done.status !== 0) throw new Error(`${source}: git ${args[0]}: ${done.stderr}`);
    return done.stdout.trim();
  };
  // The address of the source, with the commit on it: a line of code on
  // the map links to it.
  git('remote', 'add', 'origin', `https://github.com/${source}`);
  git('fetch', '-q', '--depth', '40', 'origin', commit);
  git('update-ref', 'refs/remotes/origin/main', commit);
  git('checkout', '-q', '-B', 'main', commit);
  console.log(`${source}: ${git('log', '-1', '--format=%h %cs')}`);
  return repo;
}

async function projectPictures(browser, scratch, { mapPage, openMap, save, snapshotOf, SITE }) {
  fs.mkdirSync(path.join(SITE, 'examples'), { recursive: true });
  for (const project of PROJECTS) {
    const repo = clone(scratch, project);
    const file = path.join(scratch, `${project.name}.html`);
    repo.run(['open', '--out', file, '--since', SINCE]);
    const snapshot = snapshotOf(file);
    if (/\{\{[A-Z_]+\}\}/.test(snapshot)) throw new Error(`${project.name}: a text of the project looks like a token of the site`);
    fs.writeFileSync(path.join(SITE, 'examples', `${project.name}.json`), `${snapshot.split(NAME).join('{{NAME}}')}\n`);

    const page = await mapPage(browser, null, { width: 1440, height: 900 }, false);
    await openMap(page, `${pathToFileURL(file).href}#${project.at}`);
    await page.waitForTimeout(400);
    // The way to the open part is above the map: a cut box says nothing.
    await page.evaluate(() => { for (const e of document.querySelectorAll('.path-box, .contains')) e.style.visibility = 'hidden'; });
    const at = await page.evaluate(drawn);
    const [x, y] = [Math.floor(at.left - EDGE), Math.max(Math.ceil(at.stage.top), Math.floor(at.top - EDGE))];
    const bottom = Math.min(Math.floor(at.stage.bottom), Math.ceil(at.bottom + EDGE));
    await save(browser, `project-${project.name}.webp`, await page.screenshot({ clip: { x, y, width: Math.ceil(at.right + EDGE) - x, height: bottom - y } }));
    await page.context().close();
  }
}

module.exports = { projectPictures };
