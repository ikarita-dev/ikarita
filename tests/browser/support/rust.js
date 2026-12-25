// The repositories of the picture of a request in a Rust app (33c) and in a
// Go app (33e):
//
// - `desk`: the library with a folder for each feature, with 14 more small
//   files, so that `+N more` hides some helpers. `clock.rs` uses each
//   of them, and the last commit changes `note12.rs`.
// - `check`: the library with 14 more folders of templates, so that `+N more`
//   hides some rows. The last commit changes two templates, one of them in a
//   row that is hidden at rest, a route file and the library crate. It has a
//   second file `pages.rs`, and a second app with the same root folder.
// - `board`: the app that holds its scripts in the program and sends e-mails.
// - `stock`: the Go module with an app for each of the five libraries.
// - `stored`: the same module after a change of one file of a package; the
//   map has another file of it as the place of the package.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');
const { write } = require('./write');

const NOTES = Array.from({ length: 14 }, (item, at) => `note${String(at).padStart(2, '0')}`);

function rustPages(scratch, out) {
  const desk = ScratchRepo.ofExample(scratch, 'desk', 'rust-request-library', 'desk');
  write(desk.root, Object.fromEntries(NOTES.map((name) => [`src/${name}.rs`, `//! The words of ${name}.\n\npub const TEXT: &str = "${name}";\n`])));
  const source = (file) => path.join(desk.root, 'src', file);
  fs.appendFileSync(source('main.rs'), NOTES.map((name) => `mod ${name};\n`).join(''));
  fs.appendFileSync(source('clock.rs'), `\npub fn words() -> [&'static str; 14] {\n    [${NOTES.map((name) => `crate::${name}::TEXT`).join(', ')}]\n}\n`);
  desk.commitAll();
  fs.appendFileSync(source('note12.rs'), 'pub const MORE: &str = "more";\n');
  desk.commitAll();
  const check = ScratchRepo.ofExample(scratch, 'check', 'rust-request-library', 'check');
  write(check.root, Object.fromEntries(NOTES.map((name, at) => [`templates/part${name.slice(4)}/row.html`, `<p>${at}</p>\n`])));
  write(check.root, {
    'package.json': '{ "name": "desk-tools", "main": "tools.js" }\n',
    'tools.js': 'module.exports = 1;\n',
    'src/loans/pages.rs': '//! The late loans.\n\npub async fn late() -> String {\n    crate::clock::today()\n}\n',
  });
  const loans = path.join(check.root, 'src/loans/mod.rs');
  const text = fs.readFileSync(loans, 'utf8').replace('pub fn router', 'mod pages;\n\npub fn router')
    .replace('.route("/loans", post(lend))', '.route("/loans", post(lend))\n        .route("/loans/late", axum::routing::get(pages::late))');
  fs.writeFileSync(loans, text);
  check.commitAll();
  for (const file of ['templates/part12/row.html', 'templates/parts/book_row.html']) fs.appendFileSync(path.join(check.root, file), '<p>more</p>\n');
  for (const file of ['src/session.rs', 'crates/ledger/src/change.rs']) fs.appendFileSync(path.join(check.root, file), '\nconst MORE: u8 = 1;\n');
  check.commitAll();
  const board = ScratchRepo.ofExample(scratch, 'board', 'rust-request-embedded', 'board');
  const stock = ScratchRepo.ofExample(scratch, 'stock', 'go-request-workshop', 'stock');
  const pages = { desk: out(scratch, 'desk.html'), check: out(scratch, 'check.html'), board: out(scratch, 'board.html'), stock: out(scratch, 'stock.html') };
  desk.run(['open', '--out', pages.desk, '--since', 'HEAD~1']);
  check.run(['open', '--out', pages.check, '--since', 'HEAD~1']);
  board.run(['open', '--out', pages.board]);
  stock.run(['open', '--out', pages.stock]);
  fs.appendFileSync(path.join(stock.root, 'internal/store/db.go'), '\nconst more = 1\n');
  stock.commitAll();
  pages.stored = out(scratch, 'stored.html');
  stock.run(['open', '--out', pages.stored, '--since', 'HEAD~1']);
  return pages;
}

module.exports = { rustPages };
