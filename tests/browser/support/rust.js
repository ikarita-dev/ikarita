// The repositories of the picture of a request in a Rust app (33c) and in a
// Go app (33e):
//
// - `desk`: the library with a folder for each feature, with 14 more small
//   files, so that `+N more` hides some helpers. `clock.rs` uses each
//   of them, and the last commit changes `note12.rs`.
// - `hidden`: `desk`, and the last commit adds a relation to `note13.rs`,
//   which `+N more` hides and which has no change of its own.
// - `check`: the library with 14 more folders of templates, so that `+N more`
//   hides some rows. The last commit changes two templates, one of them in a
//   row that is hidden at rest, a route file and the library crate. It has a
//   second file `pages.rs`, and a second app with the same root folder.
// - `board`: the app that holds its scripts in the program and sends e-mails.
// - `clinic`: an app whose root file only joins the routers; one address uses
//   8 tables of two folders and perhaps a service.
// - `crowd`: the clinic with 14 more small files, so that its helpers stand in
//   two columns. The last commit adds one, removes one and changes one.
// - `plants`: an app that writes its queries with Diesel, with no text of SQL.
// - `twoShops`: the clinic with two Next.js apps that use one library. A page
//   of the first one is MDX, and the map does not follow it.
// - `stock`: the Go module with an app for each of the five libraries.
// - `stored`: the same module after a change of one file of a package; the
//   map has another file of it as the place of the package.
// - `club`: one crate with many folders that use each other (33i).
// - `parcel`: a folder that uses more crates than a picture has room for.
// - `plots`: a Go module with a package for each driver of a database (33i).

const fs = require('node:fs');
const path = require('node:path');
const { ScratchRepo } = require('./repo');
const { write } = require('./write');

const NOTES = Array.from({ length: 14 }, (item, at) => `note${String(at).padStart(2, '0')}`);

const cargo = (name, more) => `[package]\nname = "${name}"\nversion = "0.1.0"\nedition = "2021"\n\n[dependencies]\naxum = "0.8"\n${more}`;
const CLINIC = {
  'Cargo.toml': cargo('clinic', 'reqwest = "0.12"\nsqlx = { version = "0.8", features = ["postgres"] }\n'),
  'src/main.rs': 'mod ledger;\nmod visits;\n\n#[tokio::main]\nasync fn main() {\n    let app = axum::Router::new().merge(visits::http::router());\n    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();\n    axum::serve(listener, app).await.unwrap();\n}\n',
  'src/visits/mod.rs': 'pub mod http;\npub mod store;\n',
  'src/visits/http.rs': `use axum::{Router, routing::post};
use super::store;

const PAY: &str = "https://api.stripe.com/v1/charges";

pub fn router() -> Router {
    Router::new().route("/visits/{id}/close", post(close))
}

async fn close() -> String {
    store::load().await;
    store::finish().await;
    crate::ledger::store::book().await;
    PAY.to_owned()
}
`,
  'src/visits/store.rs': `pub async fn load() {
    sqlx::query("SELECT v.id FROM visits v JOIN animals a ON a.id = v.animal_id JOIN owners o ON o.id = a.owner_id JOIN rooms r ON r.id = v.room_id").execute(&pool()).await.unwrap();
    sqlx::query("SELECT id FROM doctors").execute(&pool()).await.unwrap();
    sqlx::query("SELECT id FROM accounts JOIN medicines ON true").execute(&pool()).await.unwrap();
}

pub async fn finish() {
    sqlx::query("UPDATE visits SET closed = true").execute(&pool()).await.unwrap();
}
`,
  'migrations/1.sql': ['visits', 'animals', 'owners', 'rooms', 'doctors', 'accounts', 'medicines', 'bookings'].map((name) => `CREATE TABLE ${name} (id INT);\n`).join(''),
  'src/ledger/mod.rs': 'pub mod store;\n',
  'src/ledger/store.rs': `pub async fn book() {
    sqlx::query("SELECT id FROM accounts JOIN bookings ON true").execute(&pool()).await.unwrap();
    sqlx::query("INSERT INTO bookings (id) VALUES (1)").execute(&pool()).await.unwrap();
}
`,
};
const PLANTS = {
  'Cargo.toml': cargo('plants', 'diesel = { version = "2", features = ["postgres"] }\n'),
  'src/main.rs': `use axum::{Router, routing::get};
use diesel::prelude::*;

diesel::table! { plants (id) { id -> Integer, } }

#[tokio::main]
async fn main() {
    let app = Router::new().route("/plants", get(list)).route("/up", get(up));
    let listener = tokio::net::TcpListener::bind("0.0.0.0:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn up() -> &'static str {
    "up"
}

async fn list() -> String {
    plants::table.count().to_string()
}
`,
};

const SHOP = (name, routes) => ({
  [`${name}/package.json`]: `{ "name": "${name}", "dependencies": { "next": "^15.0.0", "@shop/ui": "*" } }\n`,
  ...Object.fromEntries(routes.map((route) => [`${name}/app/${route}/page.tsx`, 'import { Price } from "@shop/ui";\n\nexport default function Page() { return <Price />; }\n'])),
});
const TWO_SHOPS = {
  ...Object.fromEntries(Object.entries(CLINIC).map(([file, text]) => [`clinic/${file}`, text])),
  'package.json': '{ "name": "shops", "private": true, "workspaces": ["shop", "office", "ui"] }\n',
  'ui/package.json': '{ "name": "@shop/ui", "main": "price.tsx" }\n',
  'ui/price.tsx': 'export function Price() { return null; }\n',
  ...SHOP('shop', ['bikes', 'cart']),
  'shop/app/help/page.mdx': '# Help\n',
  ...SHOP('office', ['staff', 'pay']),
};

function withNotes(scratch, folder) {
  const desk = ScratchRepo.ofExample(scratch, folder, 'rust-request-library', 'desk');
  write(desk.root, Object.fromEntries(NOTES.map((name) => [`src/${name}.rs`, `//! The words of ${name}.\n\npub const TEXT: &str = "${name}";\n`])));
  const source = (file) => path.join(desk.root, 'src', file);
  fs.appendFileSync(source('main.rs'), NOTES.map((name) => `mod ${name};\n`).join(''));
  fs.appendFileSync(source('clock.rs'), `\npub fn words() -> [&'static str; 14] {\n    [${NOTES.map((name) => `crate::${name}::TEXT`).join(', ')}]\n}\n`);
  desk.commitAll();
  return desk;
}

// The clinic with these small files, each one in use by `words.rs`.
function crowd(repo, names) {
  const { 'migrations/1.sql': tables, ...clinic } = CLINIC;
  write(repo.root, {
    ...clinic,
    'src/visits/tables.sql': tables,
    'src/main.rs': `mod rooms;\nmod words;\n${names.map((name) => `mod ${name};\n`).join('')}${CLINIC['src/main.rs'].replace('router())', 'router()).merge(rooms::router())')}`,
    'src/rooms.rs': 'use axum::{Router, routing::get};\n\npub fn router() -> Router {\n    Router::new().route("/rooms", get(list)).route("/rooms/free", get(list))\n}\n\nasync fn list() -> String {\n    sqlx::query("SELECT id FROM rooms").execute(&pool()).await.unwrap();\n    crate::words::all().concat()\n}\n',
    'src/visits/http.rs': CLINIC['src/visits/http.rs'].replace('PAY.to_owned()', 'crate::words::all().concat() + PAY'),
    'src/words.rs': `${names.map((name) => `use crate::${name};\n`).join('')}\npub fn all() -> Vec<&'static str> {\n    vec![${names.map((name) => `${name}::text()`).join(', ')}]\n}\n`,
    ...Object.fromEntries(names.map((name) => [`src/${name}.rs`, `pub fn text() -> &'static str {\n    "${name}"\n}\n`])),
  });
}

function rustPages(scratch, out) {
  const many = new ScratchRepo(scratch, 'crowd');
  crowd(many, NOTES);
  many.commitAll();
  many.git(['rm', '-q', 'src/note13.rs']);
  crowd(many, [...NOTES.slice(0, 13), 'note20']);
  fs.appendFileSync(path.join(many.root, 'src/note02.rs'), 'pub const MORE: &str = "more";\n');
  many.commitAll();
  const desk = withNotes(scratch, 'desk');
  fs.appendFileSync(path.join(desk.root, 'src/note12.rs'), 'pub const MORE: &str = "more";\n');
  desk.commitAll();
  const hidden = withNotes(scratch, 'hidden');
  const session = path.join(hidden.root, 'src/session.rs');
  fs.appendFileSync(session, `\npub const FIRST: [&str; 13] = [${NOTES.slice(0, 13).map((name) => `crate::${name}::TEXT`).join(', ')}];\n`);
  hidden.commitAll();
  fs.appendFileSync(session, 'pub const LAST: &str = crate::note13::TEXT;\n');
  hidden.commitAll();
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
  const small = Object.entries({ clinic: CLINIC, plants: PLANTS, twoShops: TWO_SHOPS }).map(([name, files]) => {
    const repo = new ScratchRepo(scratch, name);
    write(repo.root, files);
    repo.commitAll();
    return [name, repo];
  });
  const pages = { desk: out(scratch, 'desk.html'), hidden: out(scratch, 'hidden.html'), check: out(scratch, 'check.html'), board: out(scratch, 'board.html'), stock: out(scratch, 'stock.html') };
  pages.crowd = out(scratch, 'crowd.html');
  many.run(['open', '--out', pages.crowd, '--since', 'HEAD~1']);
  desk.run(['open', '--out', pages.desk, '--since', 'HEAD~1']);
  hidden.run(['open', '--out', pages.hidden, '--since', 'HEAD~1']);
  check.run(['open', '--out', pages.check, '--since', 'HEAD~1']);
  board.run(['open', '--out', pages.board]);
  stock.run(['open', '--out', pages.stock]);
  for (const [name, repo] of small) {
    pages[name] = out(scratch, `${name}.html`);
    repo.run(['open', '--out', pages[name]]);
  }
  fs.appendFileSync(path.join(stock.root, 'internal/store/db.go'), '\nconst more = 1\n');
  stock.commitAll();
  pages.stored = out(scratch, 'stored.html');
  stock.run(['open', '--out', pages.stored, '--since', 'HEAD~1']);
  for (const [name, example] of [['club', 'rust-request-modules'], ['parcel', 'rust-request-crates'], ['plots', 'go-request-packages']]) {
    pages[name] = out(scratch, `${name}.html`);
    ScratchRepo.ofExample(scratch, name, example, name).run(['open', '--out', pages[name]]);
  }
  return pages;
}

module.exports = { rustPages };
