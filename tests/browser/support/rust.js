// The repositories of the picture of a request in a Rust app (33c):
//
// - `desk`: the library with a folder for each feature, with 14 more small
//   files, so that `+N more` hides some helpers. `clock.rs` uses each
//   of them, and the last commit changes `note12.rs`.
// - `board`: the app that holds its scripts in the program and sends e-mails.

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
  const board = ScratchRepo.ofExample(scratch, 'board', 'rust-request-embedded', 'board');
  const pages = { desk: out(scratch, 'desk.html'), board: out(scratch, 'board.html') };
  desk.run(['open', '--out', pages.desk, '--since', 'HEAD~1']);
  board.run(['open', '--out', pages.board]);
  return pages;
}

module.exports = { rustPages };
