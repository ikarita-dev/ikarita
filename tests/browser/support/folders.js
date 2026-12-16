// The two small repositories of the tests of the folder rows of the tree
// (12d, "The rows"; D167), written by the global setup in its scratch
// folder:
//
// - `shelf`: a crate in the root folder with modules in `src/`, and a
//   workspace with crates in `crates/`. The compared point has one more
//   crate (removed now) and an older file of a module.
// - `garden`: a Go module in the root folder with nested packages, and a
//   second Go module in `tools/sync` with its own nested package.

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');

function write(root, files) {
  for (const [name, text] of Object.entries(files)) {
    fs.mkdirSync(path.dirname(path.join(root, name)), { recursive: true });
    fs.writeFileSync(path.join(root, name), text);
  }
}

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

// Writes the two repositories and their pages; gives the paths of the
// pages by name.
function folderPages(scratch, out) {
  const shelf = new ScratchRepo(scratch, 'shelf');
  write(shelf.root, SHELF_BEFORE);
  shelf.commitAll();
  shelf.git(['rm', '-r', '-q', '--', '.']);
  write(shelf.root, SHELF);
  shelf.commitAll();
  const garden = new ScratchRepo(scratch, 'garden');
  write(garden.root, GARDEN);
  garden.commitAll();
  const pages = { shelf: out(scratch, 'shelf.html'), garden: out(scratch, 'garden.html') };
  shelf.run(['open', '--out', pages.shelf, '--since', 'HEAD~1']);
  garden.run(['open', '--out', pages.garden]);
  return pages;
}

module.exports = { folderPages };
