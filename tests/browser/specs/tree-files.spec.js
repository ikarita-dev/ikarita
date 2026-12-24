// The list "Parts" against the files of git and the order of the file list
// of GitHub (33a, D750), and the names that never leave the computer
// (14a, "What a snapshot must never hold", 7; D757). No browser.

const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { test, expect } = require('@playwright/test');
const { ROOT } = require('../support/repo');
const { NOT_COMMITTED } = require('../support/folders');
const { LEAVING } = require('../support/leaving');
const { pages, snapshot, snapshotText } = require('../support/page');

const files = (names) => names.map((file) => fs.readFileSync(path.join(ROOT, 'crates/view/files/js', file), 'utf8')).join('\n');
const { treeModel } = vm.runInNewContext(`${files(['dom.js', 'words.js', 'shapes.js', 'treerows.js'])}\n({ treeModel });`, {});

// The rows that the page of GitHub shows for a folder: the folders first,
// each group in the order of the bytes, a folder with its `/`; a chain of
// folders with one folder each is one row, but the folder of a third party
// is one closed row (12d).
function github(paths) {
  const folders = new Map();
  const files = [];
  for (const item of paths) {
    const at = item.indexOf('/');
    if (at === -1) files.push(item);
    else {
      const name = item.slice(0, at + 1);
      folders.set(name, [...(folders.get(name) || []), item.slice(at + 1)]);
    }
  }
  const bytes = (a, b) => Buffer.compare(Buffer.from(a), Buffer.from(b));
  const rows = [...folders].sort(([a], [b]) => bytes(a, b)).map(([name, below]) => {
    let inside = github(below);
    let label = name;
    if (inside.length === 1 && inside[0].inside && name !== 'vendor/') [label, inside] = [name + inside[0].label, inside[0].inside];
    return { label, inside };
  });
  return [...rows, ...files.sort(bytes).map((label) => ({ label }))];
}

for (const key of ['library', 'shelf', 'garden']) {
  test(`the list of ${key} has the rows of the page of GitHub, in its order`, () => {
    const made = treeModel(snapshot(pages()[key]), false);
    const paths = fs.readFileSync(`${pages()[key]}.git`, 'utf8').split('\0').filter(Boolean);
    const compare = (parent, rows, at) => {
      const nodes = parent.children.map((child) => made.nodes.get(child)).filter((node) => !node.alone);
      expect(nodes.map((node) => node.label), at || 'the root folder').toEqual(rows.map((row) => row.label));
      nodes.forEach((node, index) => {
        if (node.why === 'third-party code') expect(node.children).toEqual([]);
        else if (rows[index].inside) compare(node, rows[index].inside, at + rows[index].label);
      });
    };
    compare(made.nodes.get(''), github(paths), '');
  });
}

test('a page that leaves the computer has no name of a file that is in no commit; the local page has it', () => {
  const draft = path.basename(NOT_COMMITTED);
  expect(fs.readFileSync(pages().library, 'utf8')).not.toContain(draft);
  const local = snapshotText(pages().libraryLocal);
  expect(local).toContain(draft);
  expect(sentBy(pages().libraryLocal)).not.toContain(draft);
});

// The snapshot that the button `Share` of a local page locks (14c, step 3).
function sentBy(page) {
  const text = snapshotText(page).replaceAll('\\u003c', '<');
  const { sharedSnapshot } = vm.runInNewContext(`${files(['words.js', 'sendshare.js']).replaceAll('{{NAME}}', 'x')}\n({ sharedSnapshot });`, { dataText: () => text });
  return sharedSnapshot('');
}

for (const name of LEAVING) {
  test(`${name}: the button Share sends the map of \`open --out\`, with no name of a file that is in no commit (D780)`, () => {
    expect(snapshotText(pages()[`leaving-${name}-local`])).toContain('secretzq');
    const out = fs.readFileSync(pages()[`leaving-${name}`], 'utf8');
    expect(out).not.toContain('secretzq');
    const sent = sentBy(pages()[`leaving-${name}-local`]);
    expect(sent).not.toContain('secretzq');
    const { made, mode, ...file } = snapshot(pages()[`leaving-${name}`]);
    const { made: madeSent, mode: modeSent, ...rest } = JSON.parse(sent);
    expect(rest).toEqual(file);
  });
}
