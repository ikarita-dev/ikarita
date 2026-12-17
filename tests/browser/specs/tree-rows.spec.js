// The rows of the tree as a pure function of the parts (12d, "The rows";
// D167): the folder rows, the row of the repository and the root crate,
// the order, the names and the rows that are open at the start. No
// browser: the test runs the files of the script in a context of Node.

const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { test, expect } = require('@playwright/test');
const { ROOT } = require('../support/repo');

// `treeModel` from the files of the view, in the order of the page.
function load() {
  const files = ['dom.js', 'words.js', 'shapes.js', 'treerows.js']
    .map((file) => fs.readFileSync(path.join(ROOT, 'crates/view/files/js', file), 'utf8'));
  return vm.runInNewContext(`${files.join('\n')}\n({ treeModel });`, {});
}
const { treeModel } = load();

// A part of the map data, with only the keys that the tree reads: the role
// and the word, never a kind (D204).
function part(name, role, word, label, parent, file) {
  return { name, role, form: 'plain', word, label, parent, code: { path: file, line: null } };
}
const crate = (label, file) => part(`crate:${label}`, 'app', 'crate', label, null, file);
const mod = (crateLabel, pathText, file) => {
  const segments = pathText.split('::');
  const parent = segments.length === 1 ? `crate:${crateLabel}` : `module:${crateLabel}::${segments.slice(0, -1).join('::')}`;
  return part(`module:${crateLabel}::${pathText}`, 'inside', 'module', segments[segments.length - 1], parent, file);
};
const goModule = (folder, label) => part(`go-module:${folder}`, 'app', 'Go module', label, null, folder === '.' ? 'go.mod' : `${folder}/go.mod`);
const goPackage = (moduleFolder, label, file) => {
  const full = moduleFolder === '.' ? label : (label === '.' ? moduleFolder : `${moduleFolder}/${label}`);
  return part(`go-package:${full}`, 'inside', 'Go package', label, `go-module:${moduleFolder}`, file);
};

// The tree as text: one line for each row, two spaces for each depth, the
// name, `+` when it is open at the start, and the key in brackets.
function outline(model) {
  const lines = [];
  const walk = (key, depth) => {
    const node = model.nodes.get(key);
    lines.push(`${'  '.repeat(depth)}${node.label}${model.opened.includes(key) ? ' +' : ''} [${key}]`);
    for (const child of node.children) walk(child, depth + 1);
  };
  walk('', 0);
  return lines;
}

test('the root crate is one row with the repository, its modules are under its source folder, the crates under their folders', () => {
  const model = treeModel('shelf', [
    crate('shelf', 'src/lib.rs'),
    mod('shelf', 'config', 'src/config.rs'),
    mod('shelf', 'accounts', 'src/accounts/mod.rs'),
    mod('shelf', 'accounts::login', 'src/accounts/login.rs'),
    mod('shelf', 'admin', 'src/admin/mod.rs'),
    mod('shelf', 'admin::users', 'src/admin/users.rs'),
    mod('shelf', 'cli', 'src/cli.rs'),
    crate('mail-links', 'crates/mail-links/src/lib.rs'),
    crate('card-payments', 'crates/card-payments/src/lib.rs'),
    mod('card-payments', 'webhook', 'crates/card-payments/src/webhook.rs'),
  ]);
  expect(outline(model)).toEqual([
    'shelf []',
    '  crates/ + [dir:crates]',
    '    card-payments [crate:card-payments]',
    '      webhook [module:card-payments::webhook]',
    '    mail-links [crate:mail-links]',
    '  src/ + [crate:shelf]',
    '    accounts [module:shelf::accounts]',
    '      login [module:shelf::accounts::login]',
    '    admin [module:shelf::admin]',
    '      users [module:shelf::admin::users]',
    '    cli [module:shelf::cli]',
    '    config [module:shelf::config]',
  ]);
  const source = model.nodes.get('crate:shelf');
  expect(source).toMatchObject({ type: 'part', source: true, title: 'crate shelf: its code is in src/' });
  expect(model.nodes.get('dir:crates')).toMatchObject({ type: 'folder', part: null, title: 'folder crates/' });
  expect(model.nodes.get('').carries).toBe(null);
});

test('the source folder row of the root crate is closed at the start when level 1 has more than five code parts', () => {
  const others = ['a', 'b', 'c', 'd', 'e'].map((label) => crate(label, `crates/${label}/src/lib.rs`));
  const model = treeModel('big', [crate('big', 'src/main.rs'), mod('big', 'cli', 'src/cli.rs'), ...others]);
  expect(model.opened).toEqual(['dir:crates']);
  const few = treeModel('small', [crate('small', 'src/main.rs'), mod('small', 'cli', 'src/cli.rs'), ...others.slice(1)]);
  expect(few.opened).toEqual(['dir:crates', 'crate:small']);
});

test('a root crate with no module has no row: the row of the repository carries it', () => {
  const model = treeModel('tiny', [crate('tiny', 'src/main.rs'), crate('helper', 'helper/src/lib.rs')]);
  expect(outline(model)).toEqual(['tiny []', '  helper [crate:helper]']);
  expect(model.nodes.get('').carries).toBe('crate:tiny');
});

test('a repository with one crate in the root folder keeps two rows: the repository and src/', () => {
  const model = treeModel('one', [crate('one', 'src/lib.rs'), mod('one', 'parse', 'src/parse.rs')]);
  expect(outline(model)).toEqual(['one []', '  src/ + [crate:one]', '    parse [module:one::parse]']);
});

test('crates in folders that hold one crate each need no folder row; a custom root file gives its own folder', () => {
  const model = treeModel('flat', [
    crate('api', 'api/src/lib.rs'),
    crate('core', 'core/src/lib.rs'),
    crate('gen', 'tools/gen/main.rs'),
    crate('runner', 'tools/runner/src/bin/run.rs'),
  ]);
  expect(outline(model)).toEqual([
    'flat []',
    '  tools/ + [dir:tools]',
    '    gen [crate:gen]',
    '    runner [crate:runner]',
    '  api [crate:api]',
    '  core [crate:core]',
  ]);
});

test('the order: rows with rows inside, then rows with nothing inside, each by name in byte order, then the data stores', () => {
  const model = treeModel('shop', [
    crate('zeta', 'zeta/src/lib.rs'),
    mod('zeta', 'inner', 'zeta/src/inner.rs'),
    crate('alpha', 'alpha/src/lib.rs'),
    crate('Beta', 'Beta/src/lib.rs'),
    part('d1:shop-db', 'data', 'D1 database', 'shop-db', null, 'zeta/wrangler.toml'),
    part('kv:CACHE', 'data', 'KV namespace', 'CACHE', null, 'zeta/wrangler.toml'),
    crate('omega', 'libs/omega/src/lib.rs'),
  ]);
  expect(outline(model).slice(1)).toEqual([
    '  libs/ + [dir:libs]',
    '    omega [crate:omega]',
    '  zeta [crate:zeta]',
    '    inner [module:zeta::inner]',
    '  Beta [crate:Beta]',
    '  alpha [crate:alpha]',
    '  CACHE [kv:CACHE]',
    '  shop-db [d1:shop-db]',
  ]);
});

test('the packages of a Go module follow their folders; a package folder that holds packages is one row', () => {
  const model = treeModel('garden', [
    goModule('.', 'example.com/garden'),
    goPackage('.', '.', 'garden.go'),
    goPackage('.', 'cmd/garden', 'cmd/garden/main.go'),
    goPackage('.', 'internal/api', 'internal/api/api.go'),
    goPackage('.', 'internal/api/v2', 'internal/api/v2/v2.go'),
    goPackage('.', 'internal/store', 'internal/store/store.go'),
    goModule('tools/sync', 'tools/sync'),
    goPackage('tools/sync', '.', 'tools/sync/main.go'),
    goPackage('tools/sync', 'internal/plan/steps', 'tools/sync/internal/plan/steps/steps.go'),
  ]);
  expect(outline(model)).toEqual([
    'garden []',
    '  cmd/ + [dir:cmd]',
    '    garden [go-package:cmd/garden]',
    '  internal/ + [dir:internal]',
    '    api [go-package:internal/api]',
    '      v2 [go-package:internal/api/v2]',
    '    store [go-package:internal/store]',
    '  tools/ + [dir:tools]',
    '    sync [go-module:tools/sync]',
    '      internal/plan/ [dir:tools/sync/internal/plan]',
    '        steps [go-package:tools/sync/internal/plan/steps]',
    '      . [go-package:tools/sync]',
    '  . [go-package:.]',
  ]);
  expect(model.nodes.get('').carries).toBe('go-module:.');
  expect(model.nodes.get('go-module:tools/sync').title).toBe('Go module tools/sync');
  expect(model.nodes.get('go-package:internal/api/v2').title).toBe('Go package internal/api/v2');
});

test('a crate and a Go module both in the root folder keep their own rows and today\'s labels', () => {
  const model = treeModel('mixed', [
    crate('mixed', 'src/lib.rs'),
    mod('mixed', 'util', 'src/util.rs'),
    goModule('.', 'example.com/mixed'),
    goPackage('.', 'internal/x', 'internal/x/x.go'),
  ]);
  expect(outline(model)).toEqual([
    'mixed []',
    '  example.com/mixed [go-module:.]',
    '    internal/x [go-package:internal/x]',
    '  mixed [crate:mixed]',
    '    util [module:mixed::util]',
  ]);
  expect(model.opened).toEqual([]);
  expect(model.nodes.get('').carries).toBe(null);
});

test('the folders and the files of a language that the page does not know follow the same rules', () => {
  const app = (folder, file) => part(`ruby-app:${folder}`, 'app', 'Rails app', folder, null, file);
  const inside = (word, pathText, parent, file) => part(`ruby-${word}:${pathText}`, 'inside', word, pathText.split('/').pop(), parent, file);
  const model = treeModel('later', [
    app('web/shop', 'web/shop/Gemfile'),
    inside('folder', 'web/shop/app/models', 'ruby-app:web/shop', 'web/shop/app/models/models.rb'),
    inside('class', 'web/shop/app/models/cart.rb', 'ruby-folder:web/shop/app/models', 'web/shop/app/models/cart.rb'),
    part('gem-service:stripe', 'outside', 'payment API', 'stripe', null, 'web/shop/Gemfile'),
    part('ruby-cron:nightly', 'job', 'scheduled task', 'nightly', null, 'web/shop/recurring.yml'),
  ]);
  expect(outline(model)).toEqual([
    'later []',
    '  web/ + [dir:web]',
    '    shop [ruby-app:web/shop]',
    '      app/ [dir:web/shop/app]',
    '        models [ruby-folder:web/shop/app/models]',
    '          cart.rb [ruby-class:web/shop/app/models/cart.rb]',
    '  nightly [ruby-cron:nightly]',
    '  stripe [gem-service:stripe]',
  ]);
  expect(model.nodes.get('gem-service:stripe').title).toBe('payment API stripe, outside service');
});
