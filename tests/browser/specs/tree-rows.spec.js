// The rows of the list "Parts" as a pure function of the snapshot (12d,
// "The rows"; D750 to D756): the rows of the disk, the parts under a row,
// a chain of folders in one row, the reasons, the signs and the rows that
// are open at the start. No browser: the test runs the files of the
// script in a context of Node.

const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { test, expect } = require('@playwright/test');
const { ROOT } = require('../support/repo');

// `treeModel` from the files of the view, in the order of the page.
const source = ['dom.js', 'words.js', 'shapes.js', 'treerows.js']
  .map((file) => fs.readFileSync(path.join(ROOT, 'crates/view/files/js', file), 'utf8')).join('\n');
const { treeModel } = vm.runInNewContext(`${source}\n({ treeModel });`, {});

const part = (name, role, word, label, file) => ({ name, role, form: 'plain', word, label, parent: null, code: file ? { path: file, line: null } : { line: null } });
const crate = (label) => part(`crate:${label}`, 'app', 'crate', label, `${label}/src/lib.rs`);

function model(rows, { words = [], parts = [], removed = null, changed = false } = {}) {
  const change = removed && { removedParts: removed };
  return treeModel({ repository: 'shop', tree: { words, rows }, now: { parts }, change }, changed);
}

// The list as text: two spaces for each depth, the name, `+` when it is
// open at the start, the words after the name, and the key.
function outline(made) {
  const lines = [];
  const walk = (key, depth) => {
    const node = made.nodes.get(key);
    lines.push(`${'  '.repeat(depth)}${node.label}${made.opened.includes(key) ? ' +' : ''}${node.why ? ` · ${node.why}` : ''} [${key}]`);
    for (const child of node.children) walk(child, depth + 1);
  };
  for (const key of ['', '//']) if (made.nodes.has(key)) walk(key, 0);
  return lines;
}

test('the rows of the disk keep their order; a row with no part says its reason, a part with another name says its name', () => {
  const parts = [crate('shop-api'), part('module:shop-api::auth', 'inside', 'module', 'auth')];
  const made = model([
    ['0/.github/', ['0/workflows/', '0/ci.yml']],
    ['api/', 0, ['src/', 'auth.rs', 1, 'lib.rs'], '1/Cargo.toml'],
    ['2/tests/', '2/a.rs'],
    '1/Cargo.toml',
  ], { words: ['CI', 'settings', 'test code'], parts });
  expect(outline(made)).toEqual([
    'shop + []',
    '  .github/workflows/ · CI [dir:.github/workflows]',
    '    ci.yml · CI [/.github/workflows/ci.yml]',
    '  api/ · shop-api [crate:shop-api]',
    '    src/ [dir:api/src]',
    '      auth.rs [module:shop-api::auth]',
    '      lib.rs · part of crate shop-api [/api/src/lib.rs]',
    '    Cargo.toml · settings [/api/Cargo.toml]',
    '  tests/ · test code [dir:tests]',
    '    a.rs · test code [/tests/a.rs]',
    '  Cargo.toml · settings [/Cargo.toml]',
  ]);
  // The list gives the part the path of its code (14a, D751).
  expect(parts[1].code.path).toBe('api/src/auth.rs');
  expect(made.nodes.get('dir:.github').key).toBe('dir:.github/workflows');
  expect(made.nodes.get('dir:tests').title).toBe('tests/ · test code');
  expect(made.nodes.get('crate:shop-api').title).toBe('api/ · crate shop-api');
  // Grey: a row with no box at or below it.
  expect(['dir:tests', 'dir:api/src', '/Cargo.toml'].map((key) => made.nodes.get(key).bare)).toEqual([true, false, true]);
});

test('a part that is no folder and no file is a row under its file or its folder', () => {
  const parts = [
    part('go-module:sync', 'app', 'Go module', 'sync', 'sync/go.mod'), part('go-package:sync', 'inside', 'Go package', '.', 'sync/main.go'),
    part('module:a::b', 'inside', 'module', 'b'), part('module:a::b::c', 'inside', 'module', 'c'),
    crate('x'), part('go-module:x', 'app', 'Go module', 'x', 'x/go.mod'),
  ];
  const made = model([['sync/', 0, 1, 'main.go'], ['x/', -1, 4, 5, 'b.rs', 2, 3]], { parts });
  expect(outline(made)).toEqual([
    'shop + []',
    '  sync/ [go-module:sync]',
    '    . · Go package [go-package:sync]',
    '    main.go · part of Go module sync [/sync/main.go]',
    '  x/ + [dir:x]',
    '    x · crate [crate:x]',
    '    x · Go module [go-module:x]',
    '    b.rs [module:a::b]',
    '      c · module [module:a::b::c]',
  ]);
  expect(made.nodes.get('module:a::b::c').alone).toBe(true);
});

test('the parts with no folder and no file stand outside the folder; no part is lost', () => {
  const parts = [crate('api'), part('d1:db', 'data', 'D1 database', 'db', 'api/wrangler.toml'), part('service:mail', 'outside', 'email service', 'Mail', 'api/a.rs')];
  const made = model([['api/', 0]], { parts });
  expect(outline(made)).toEqual(['shop + []', '  api/ [crate:api]', 'Outside the folder + [//]', '  Mail [service:mail]', '  db [d1:db]']);
  expect(made.nodes.get('service:mail').title).toBe('email service Mail, outside service');
  // A code part that the rows do not name is there too, not lost.
  expect(outline(model([], { parts })).at(-1)).toBe('  db [d1:db]');
  expect(model([], { parts }).nodes.has('crate:api')).toBe(true);
});

test('the row of the repository carries the App of the root folder', () => {
  const made = model([0, ['0/tests/', '0/a.php'], '1/index.php'], { words: ['test code', 'code in no part'], parts: [part('php-app:.', 'app', 'CakePHP app', 'shop', 'composer.json')] });
  expect(made.nodes.get('').carries).toBe('php-app:.');
  expect(made.opened).toEqual(['', '//']);
});

test('a chain of folders is one row that keeps each part on its name', () => {
  const parts = [crate('a'), crate('b'), crate('c')];
  const made = model([['a/', 0, ['b/', 1, 'x']], ['c/', 2, ['src/', 'lib.rs']], ['2 files/', ['3/d/', 'x']], ['0/e/', ['f/', 'x']]], { words: ['data files, 3 files not listed', '', '', 'CI'], parts });
  expect(outline(made).filter((line) => line.includes('/'))).toEqual([
    '  a/b/ [crate:b]',
    '    x · part of crate b [/a/b/x]',
    '  c/src/ [crate:c]',
    '    lib.rs · part of crate c [/c/src/lib.rs]',
    '  2 files/d/ · CI [dir:2 files/d]',
    '    x [/2 files/d/x]',
    '  e/ · data files, 3 files not listed [dir:e]',
    '    f/ [dir:e/f]',
    '      x [/e/f/x]',
  ]);
  expect(made.nodes.get('crate:a').key).toBe('crate:b');
  expect(made.nodes.get('crate:a').steps.map((step) => [step.name, step.part.name])).toEqual([['a/', 'crate:a'], ['b/', 'crate:b']]);
  // The row of the crate has also the key of the folder in its name.
  expect(made.nodes.get('dir:c/src').key).toBe('crate:c');
  expect(made.nodes.get('/c/src/lib.rs').parent).toBe('dir:c/src');
});

test('a name with a digit, a sign or a slash after it is not read as a reason', () => {
  const made = model([['12/', '3/7'], ['+/', '0?/new file.txt'], '404.html', '~backup'], { words: ['a', 'b', 'c', 'd'] });
  expect(outline(made).slice(1)).toEqual([
    '  12/ [dir:12]', '    7 · d [/12/7]', '  +/ [dir:+]', '    new file.txt · a [/+/new file.txt]', '  404.html [/404.html]', '  ~backup [/~backup]',
  ]);
  expect(made.nodes.get('/+/new file.txt').sign).toBe('?');
});

test('only the change view has the removed rows and parts', () => {
  const parts = [crate('api')];
  const removed = [crate('old'), part('module:api::gone', 'inside', 'module', 'gone', 'api/src/lib.rs')];
  const rows = [['api/', 0, ['src/', 'lib.rs', -1, 2]], ['-/old/', 1, '-/lib.rs'], '-/gone.md'];
  expect(outline(model(rows, { parts, removed }))).toEqual(['shop + []', '  api/src/ [crate:api]', '    lib.rs · part of crate api [/api/src/lib.rs]']);
  const changed = model(rows, { parts, removed, changed: true });
  expect(outline(changed)).toEqual([
    'shop + []', '  api/src/ [crate:api]', '    lib.rs · part of crate api [/api/src/lib.rs]', '      gone · module [module:api::gone]',
    '  old/ [crate:old]', '    lib.rs · part of crate old [/old/lib.rs]', '  gone.md [/gone.md]',
  ]);
  expect(changed.nodes.get('/gone.md').sign).toBe('-');
});

test('a folder above a removed App is open at the start in each view, although only the change view has the App', () => {
  const app = (label) => crate(label);
  const open = (rows, parts, removed) => [false, true].map((changed) => model(rows, { parts, removed, changed }).opened);
  // Its row is gone; it is deep in a gone folder; its folder is still there.
  const gone = open([['old/', 'keep.md', ['-/x/', 1, '-/lib.rs']], ['far/', 'keep.md', ['-/a/', '-/b.md', ['-/y/', 2]]], ['docs/', 'a.md']], [crate('api')], [app('x'), app('y')]);
  expect(gone[0]).toEqual(expect.arrayContaining(['dir:old', 'dir:far']));
  expect(gone[0]).not.toContain('dir:docs');
  // Each row that the change view opens is open here too, when it is here.
  const plain = model([['old/', 'keep.md', ['x/', 1, 'lib.md']], ['mix/', -1, 2, 'keep.md']], { parts: [crate('api')], removed: [app('x'), app('y')] });
  expect(plain.opened).toEqual(expect.arrayContaining(['dir:old', 'dir:mix']));
  expect(plain.opened).not.toContain('dir:old/x');
  // A removed part that is no App opens nothing.
  expect(open([['old/', 'keep.md', '-/m.rs', 1]], [crate('api')], [part('module:m', 'inside', 'module', 'm')])[0]).toEqual(['', '//']);
});
