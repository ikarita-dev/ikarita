// The scratch repositories of the tests of the page (16b, "The rules of
// all tests"): a new folder outside the repository of ikarita, git with no
// setting of the developer, a fixed author and fixed dates, and the release
// build of the tool with `CI=true`.

const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const { execFileSync, spawnSync } = require('node:child_process');

// The name of the tool: its one definition is in the model crate (D148).
const ROOT = path.resolve(__dirname, '..', '..', '..');
const NAME = /"([a-z]+)"/.exec(fs.readFileSync(path.join(ROOT, 'crates/model/src/name.rs'), 'utf8'))[1];
const BINARY = path.join(ROOT, 'target', 'release', NAME);
const EXAMPLES = path.join(ROOT, 'testdata', 'examples');

// The values of the user and of the computer that the snapshot must never
// hold (14a, "Tests", 1).
const AUTHOR = { name: 'Page Test Author', email: 'page-author@example.com' };
const USER = 'page-test-user';

// The PATH with each folder that holds the tool replaced by a folder of
// links to its other entries, so that "no tool on the PATH" is true on each
// computer and its `cargo` or `git` stays (16b, `path_without_tool`).
function pathWithoutTool(scratch) {
  const folders = (process.env.PATH || '').split(path.delimiter).filter(Boolean);
  return folders.map((folder, at) => {
    const has = [NAME, `${NAME}.exe`].some((file) => fs.existsSync(path.join(folder, file)));
    if (!has) return folder;
    const links = path.join(scratch, `path-${at}`);
    fs.mkdirSync(links, { recursive: true });
    for (const entry of fs.readdirSync(folder)) {
      if (entry !== NAME && entry !== `${NAME}.exe`) fs.symlinkSync(path.join(folder, entry), path.join(links, entry));
    }
    return links;
  }).join(path.delimiter);
}

// The isolated environment of git and of the tool in the scratch folder.
function isolated(scratch, pathText) {
  const home = path.join(scratch, 'home');
  const env = {
    PATH: pathText,
    GIT_CONFIG_GLOBAL: '/dev/null',
    GIT_CONFIG_NOSYSTEM: '1',
    GIT_CONFIG_COUNT: '4',
    GIT_CONFIG_KEY_0: 'maintenance.auto',
    GIT_CONFIG_VALUE_0: 'false',
    GIT_CONFIG_KEY_1: 'gc.auto',
    GIT_CONFIG_VALUE_1: '0',
    GIT_CONFIG_KEY_2: 'core.fsmonitor',
    GIT_CONFIG_VALUE_2: 'false',
    GIT_CONFIG_KEY_3: 'user.useConfigOnly',
    GIT_CONFIG_VALUE_3: 'true',
    GIT_AUTHOR_NAME: AUTHOR.name,
    GIT_AUTHOR_EMAIL: AUTHOR.email,
    GIT_AUTHOR_DATE: '2026-01-01T00:00:00Z',
    GIT_COMMITTER_NAME: AUTHOR.name,
    GIT_COMMITTER_EMAIL: AUTHOR.email,
    GIT_COMMITTER_DATE: '2026-01-01T00:00:00Z',
    HOME: home,
    USER,
    LOGNAME: USER,
    XDG_CACHE_HOME: path.join(home, '.cache'),
    XDG_DATA_HOME: path.join(home, '.local', 'share'),
    TMPDIR: path.join(scratch, 'tmp'),
    CI: 'true',
  };
  // `cargo` and `go` of the developer with a new HOME: where rustup and
  // cargo keep their files, and the caches of go.
  const realHome = os.homedir();
  env.RUSTUP_HOME = process.env.RUSTUP_HOME || path.join(realHome, '.rustup');
  env.CARGO_HOME = process.env.CARGO_HOME || path.join(realHome, '.cargo');
  for (const key of ['RUSTUP_TOOLCHAIN', 'GOROOT', 'GOCACHE', 'GOMODCACHE']) {
    if (process.env[key]) env[key] = process.env[key];
  }
  return env;
}

// Copies each regular file of the folder into the repository.
function copyFiles(from, to) {
  for (const entry of fs.readdirSync(from, { withFileTypes: true })) {
    const source = path.join(from, entry.name);
    const target = path.join(to, entry.name);
    if (entry.isDirectory()) {
      fs.mkdirSync(target, { recursive: true });
      copyFiles(source, target);
    } else if (entry.isFile()) {
      fs.copyFileSync(source, target);
    }
  }
}

// A scratch repository: `<name>-before` committed, then `<name>` committed
// over it, as the tests of the commands make the compared point.
// The name of the folder of the repository is the name that the page
// shows (`repo`, or the name that the pictures of the site use).
class ScratchRepo {
  constructor(scratch, folder, name = 'repo') {
    this.folder = path.join(scratch, folder);
    this.root = path.join(this.folder, name);
    for (const sub of ['home', 'tmp', name]) fs.mkdirSync(path.join(this.folder, sub), { recursive: true });
    this.env = isolated(this.folder, pathWithoutTool(this.folder));
    this.git(['-c', 'init.defaultBranch=main', 'init', '-q']);
  }

  git(args) {
    return execFileSync('git', ['-C', this.root, ...args], { env: this.env, encoding: 'utf8' });
  }

  commitAll() {
    this.git(['add', '-A']);
    this.git(['commit', '-q', '--no-verify', '--allow-empty', '-m', 'test']);
  }

  // The example and its `-before` example as the compared point.
  static withComparedPoint(scratch, folder, example, name = 'repo') {
    const repo = new ScratchRepo(scratch, folder, name);
    copyFiles(path.join(EXAMPLES, `${example}-before`, 'repo'), repo.root);
    repo.commitAll();
    repo.git(['rm', '-r', '-q', '--', '.']);
    copyFiles(path.join(EXAMPLES, example, 'repo'), repo.root);
    repo.commitAll();
    return repo;
  }

  // The example in one commit, with no compared point.
  static ofExample(scratch, folder, example, name = 'repo') {
    const repo = new ScratchRepo(scratch, folder, name);
    copyFiles(path.join(EXAMPLES, example, 'repo'), repo.root);
    repo.commitAll();
    return repo;
  }

  // Runs the tool in the repository; gives its standard output and error.
  run(args) {
    const ran = spawnSync(BINARY, args, { cwd: this.root, env: this.env, encoding: 'utf8', stdio: ['ignore', 'pipe', 'pipe'] });
    if (ran.error || ran.status !== 0) {
      throw new Error(`${NAME} ${args.join(' ')} failed (${ran.status}): ${ran.error || ran.stderr}`);
    }
    return { stdout: ran.stdout, stderr: ran.stderr };
  }
}

module.exports = { NAME, BINARY, ROOT, EXAMPLES, AUTHOR, USER, ScratchRepo };
