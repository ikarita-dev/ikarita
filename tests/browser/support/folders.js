// The small repositories of the tests of the list "Parts" (12d, "The
// rows"; D750), written by the global setup in its scratch folder:
//
// - `shelf`: a crate in the root folder with modules in `src/`, and a
//   workspace with crates in `crates/`. The compared point has one more
//   crate (removed now) and an older file of a module.
// - `toolbox`: a workspace whose crates use nothing: its first picture keeps
//   the closed box of the folder (20b). At the compared point one crate is
//   not there, one has other code, and one more is there.
// - `garden`: a Go module in the root folder with nested packages, and a
//   second Go module in `tools/sync` with its own nested package.
// - `library`: the CakePHP app of the examples with the folders of a real
//   app that have no box: the tests, the translations, a committed
//   `vendor/`, an empty folder and the hidden files. Its compared point is
//   the example alone, and one file is in no commit.

const fs = require('node:fs');
const { ScratchRepo } = require('./repo');
const { marketPage } = require('./market');
const { write } = require('./write');

const crateToml = (name, dependencies = '') => `[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n${dependencies}`;

const SHELF = {
  'Cargo.toml': `${crateToml('shelf', '\n[dependencies]\ncard-payments = { path = "crates/card-payments" }\n')}\n[workspace]\nmembers = ["crates/*"]\nresolver = "2"\n`,
  'src/lib.rs': '//! The shelf: what the shop sells.\n\npub mod accounts;\npub mod config;\n',
  'src/accounts/mod.rs': '//! The accounts of the shop.\n\npub mod login;\n',
  'src/accounts/login.rs': '//! The login of an account.\n',
  'src/config.rs': '//! The settings of the shop.\n',
  'crates/card-payments/Cargo.toml': crateToml('card-payments'),
  'crates/card-payments/src/lib.rs': '//! The payments by card.\n\npub mod webhook;\n',
  'crates/card-payments/src/webhook.rs': '//! The webhook of the payments.\n',
};

const tool = (name, more = '', folder = 'crates') => ({
  [`${folder}/${name}/Cargo.toml`]: crateToml(name),
  [`${folder}/${name}/src/lib.rs`]: `//! The tool ${name}.\n${more}`,
});
const TOOLBOX_BASE = { 'Cargo.toml': '[workspace]\nmembers = ["crates/*", "paint/*"]\nresolver = "2"\n', ...tool('brush', '', 'paint'), ...tool('roller', '', 'paint') };
const TOOLBOX = { ...TOOLBOX_BASE, ...tool('hammer', '\npub fn hit() {}\n'), ...tool('level'), ...tool('saw') };
const TOOLBOX_BEFORE = { ...TOOLBOX_BASE, ...tool('hammer'), ...tool('level'), ...tool('file') };

const SHELF_BEFORE = {
  ...SHELF,
  'crates/card-payments/src/webhook.rs': '//! The webhook of the payments.\n\npub fn old() {}\n',
  'crates/mail-links/Cargo.toml': crateToml('mail-links'),
  'crates/mail-links/src/lib.rs': '//! The links in a mail.\n',
};

const GARDEN = {
  'go.mod': 'module example.com/garden\n\ngo 1.22\n',
  'garden.go': '// Package garden plants the beds.\npackage garden\n\nimport _ "example.com/garden/internal/store"\n',
  'cmd/garden/main.go': '// Command garden runs the garden.\npackage main\n\nimport _ "example.com/garden/internal/api"\n\nfunc main() {}\n',
  'internal/api/api.go': '// Package api serves the beds.\npackage api\n\nimport _ "example.com/garden/internal/api/v2"\n',
  'internal/api/v2/v2.go': '// Package v2 is the second version of the api.\npackage v2\n',
  'internal/store/store.go': '// Package store keeps the beds.\npackage store\n',
  'tools/sync/go.mod': 'module example.com/sync\n\ngo 1.22\n',
  'tools/sync/main.go': '// Command sync copies the beds.\npackage main\n\nimport _ "example.com/sync/internal/plan/steps"\n\nfunc main() {}\n',
  'tools/sync/internal/plan/steps/steps.go': '// Package steps plans the copy.\npackage steps\n',
};

const LIBRARY = {
  '.github/workflows/checks.yml': 'on: push\n',
  '.gitignore': '/tmp/*\n!/tmp/.gitkeep\n',
  '.htaccess': 'RewriteEngine on\n',
  'ARCHITECTURE.md': '# The library\n',
  'README.md': '# The library\n',
  'phpunit.xml': '<phpunit/>\n',
  'resources/locales/fr/default.po': 'msgid "Book"\nmsgstr "Livre"\n',
  'tests/TestCase/BookTest.php': '<?php\nclass BookTest {}\n',
  'tests/bootstrap.php': '<?php\n',
  'tmp/.gitkeep': '',
  'vendor/acme/paper/src/Paper.php': '<?php\nclass Paper {}\n',
  'vendor/acme/paper/composer.json': '{}\n',
};

// The file of the library that is in no commit.
const NOT_COMMITTED = 'config/draft-prices.php';

// Writes the repositories and their pages; gives the paths of the pages by
// name.
function folderPages(scratch, out, localPage) {
  const shelf = new ScratchRepo(scratch, 'shelf');
  write(shelf.root, SHELF_BEFORE);
  shelf.commitAll();
  shelf.git(['rm', '-r', '-q', '--', '.']);
  write(shelf.root, SHELF);
  shelf.commitAll();
  const toolbox = new ScratchRepo(scratch, 'toolbox');
  write(toolbox.root, TOOLBOX_BEFORE);
  toolbox.commitAll();
  toolbox.git(['rm', '-r', '-q', '--', '.']);
  write(toolbox.root, TOOLBOX);
  toolbox.commitAll();
  // A Rails app with one store that a gem and an npm package open.
  const gems = ScratchRepo.ofExample(scratch, 'gems', 'ruby-rails-esbuild');
  const root = (name) => `${gems.root}/${name}`;
  fs.appendFileSync(root('Gemfile'), 'gem "redis"\n');
  fs.writeFileSync(root('package.json'), fs.readFileSync(root('package.json'), 'utf8').replace('"@ai-sdk/anthropic"', '"ioredis": "5.0.0",\n    "@ai-sdk/anthropic"'));
  write(gems.root, {
    'app/javascript/store.js': 'import Redis from "ioredis";\nexport const store = new Redis();\n',
    'app/models/queue.rb': 'class Queue\n  STORE = Redis.new(url: ENV["REDIS_URL"])\nend\n',
  });
  gems.git(['add', '-A']);
  gems.commitAll();
  const garden = new ScratchRepo(scratch, 'garden');
  write(garden.root, GARDEN);
  garden.commitAll();
  const library = ScratchRepo.ofExample(scratch, 'library', 'php-cakephp-library', 'library');
  write(library.root, { 'docs/old-notes.md': '# Old notes\n' });
  library.commitAll();
  library.git(['rm', '-q', '--', 'docs/old-notes.md']);
  write(library.root, LIBRARY);
  library.git(['add', '-A', '-f']);
  library.commitAll();
  write(library.root, { [NOT_COMMITTED]: '<?php\n' });
  const pages = {
    market: marketPage(scratch, out),
    shelf: out(scratch, 'shelf.html'), toolbox: out(scratch, 'toolbox.html'), gems: out(scratch, 'gems.html'), garden: out(scratch, 'garden.html'), library: out(scratch, 'library.html'),
    libraryLocal: localPage(library, ['open', '--since', 'HEAD~1'], out(scratch, 'library-local.html')),
  };
  library.run(['open', '--out', pages.library, '--since', 'HEAD~1']);
  // The names that git gives, to compare the list with them.
  fs.writeFileSync(`${pages.library}.git`, library.git(['ls-tree', '-r', '-z', '--name-only', 'HEAD']));
  fs.writeFileSync(`${pages.shelf}.git`, shelf.git(['ls-tree', '-r', '-z', '--name-only', 'HEAD']));
  fs.writeFileSync(`${pages.garden}.git`, garden.git(['ls-tree', '-r', '-z', '--name-only', 'HEAD']));
  shelf.run(['open', '--out', pages.shelf, '--since', 'HEAD~1']);
  toolbox.run(['open', '--out', pages.toolbox, '--since', 'HEAD~1']);
  gems.run(['open', '--out', pages.gems]);
  garden.run(['open', '--out', pages.garden]);
  return pages;
}

module.exports = { folderPages, NOT_COMMITTED };
