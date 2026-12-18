---
type: Spec
title: "ikarita spec — the Rust gaps of 0.1.0-alpha.11 (Wrangler file of a Worker, constant binding names, worker::Router routes, the binary of a crate)"
description: "How 0.1.0-alpha.11 closes four gaps of Rust Workers and Rust crates: the join connects a Wrangler file to the App of its main; a binding name in a string constant joins as a literal; the routes of worker::Router are rest entry points owned by the module of their handler; each binary of a crate with a library is a part, so its lines to the library show. Draft for the lead: causes, rules, proposed decisions D361 to D368, examples, tests, order and size."
tags: [ikarita, spec, alpha-11, rust, wrangler]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-19T01:01:29+09:00" }
---

This file is the spec of `0.1.0-alpha.11`: issues #7, #14, #15 and #16. Issues #17 and #18 wait for the release of flows, because flows use their facts (small releases).
Each rule helps a person see their own app again: which database a Worker uses (#7, #14), where
a request enters (#15), and what the program does first (#16).

# The causes

All places are in `development` at `4c28fd2d` (alpha.9 plus the spec of alpha.10).

**#7. The layout of the issue already gives the line.** A scratch repository with the exact
layout of the issue (root `wrangler.jsonc`, `main = "crates/app-worker/build/index.js"`, the
crate in `crates/app-worker`, `env.d1("DB")` in `src/items.rs`) gives the relation
`module:app-worker::items` → `d1:app` with alpha.9. It also does with no root `Cargo.toml`, and
with a root `package.json`. The join treats the root folder `.` as "at or above" each crate
folder (`crates/core/src/join.rs:89-95`), and the join has not changed since alpha.7. So the
probable cause of the missing line on the real project is #14: the same layout with
`env.d1(DB_BINDING)` gives no line and the entry `binding names that are not a string literal`.

The issue still shows a real gap. The join connects a Wrangler file to code only by folder
(`join.rs:179-189`, 07e step 4). It never reads `main`. Two wrong results, reproduced with
alpha.9:

- **D (extra line).** The root Wrangler file of `app-worker` binds `DB` to `d1:app`.
  `crates/b/wrangler.toml` binds `DB` to `d1:b-db`. A library `crates/lib`, used only by `b`,
  writes `env.d1("DB")`. The map draws `crate:lib` → `d1:b-db` (right) and `crate:lib` →
  `d1:app` (wrong): the root folder is "at or above" `crates/lib`.
- **E (wrong line).** The same, with the Wrangler file of `app-worker` in `deploy/` and
  `main = "../crates/app-worker/build/index.js"`. `crate:app-worker` has no Wrangler folder, so
  step 5 takes all candidates: → `d1:app` (right) and → `d1:b-db` (wrong).

**#14.** `crates/reader-rust/src/code.rs:287-305` keeps a binding name only when the argument
is `Expr::Lit` of a string. Each other argument gives `name: None`, and
`crates/reader-rust/src/uses.rs:169-172` gives the entry and no fact (04c, rule 3 of "Binding
names").

**#15.** No pattern reads `worker::Router` (D129). The fixed entry `routes of worker::Router`
comes from `crates/reader-rust/src/entries.rs:22`; the pattern `worker-event`
(`patterns/worker.rs`) reads only `#[event(...)]`. Also, the owner of a pattern item is found by
its place, per crate, before the relations (`patterns/owner.rs:1-60`; `lib.rs:131` runs before
`lib.rs:138`). A route in `lib.rs` is owned by the crate. Its handler path `items::list` gives a
`path` fact from the crate to `module:…::items`, and the rule of containment drops that fact
(`uses.rs:202-206`). So an owner by place gives no line to the handler.

**#16.** The root file of each target is the crate part (`uses.rs:54-56`; 02d rule 3; 04c step
4). The lookup resolves `use my_crate::server` in `main.rs` correctly to the module `server` of
the library (`uses.rs:283-287`, `lookup.rs:228-237`). But `from` is the crate, and the crate
contains `server`, so containment drops the fact (`uses.rs:202-206`, D132). A binary has no
part, so no line can start at it.

# #7: the Worker of a Wrangler file

| Signal | Choice | Reason |
| --- | --- | --- |
| `main` names a file under the crate folder | **used** | It is data. The map already uses it for a job (`runs.rs:25-32`, D281), a served folder (D225) and an own host (`addresses.rs:162-168`). `worker-build` writes into `<crate>/build/`, so `main` names the crate. |
| the path in `build.command` | not used | A shell command, with many forms (`cd x && worker-build`, `cargo install … && worker-build --release x`). ikarita reads data, never a command (D227). It adds nothing when `main` is there. |
| the `worker` dependency | not a join signal | It is already the condition of a binding fact (04c). It says that a crate is a Worker, not which file it uses. |
| one Worker crate in the repository | not used | Approximate: a second Worker makes it wrong with no change in the first. The folder rule already covers one root file. |

**The rule.** The **Worker of a Wrangler file** is the App of its `main`, by the function of the
job join: the part that owns the file of `main`, else the App above the folder of `main`
(`served.rs:80`). Each scope counts: the top level and each environment with its own `main`. A
file with no `main`, or whose `main` has no App above it, has **no Worker**. 07e step 4 changes.
For each top part V of step 3:

(1) The Wrangler files of V are the files whose Worker is V. (2) When V has none: the folder rule
of today, only over the candidates of the files with no Worker. (3) The scope is the candidates
of the files of all top parts; when it is empty, all candidates (D136, as today).

Results: the layout of #7 → `d1:app` (by `main`); case D → `crate:lib` → `d1:b-db` only; case E
→ `crate:app-worker` → `d1:app` only. A JavaScript Worker (`main = "src/index.ts"`) and the
classic template (`crates/x/wrangler.toml`, `main = "build/worker/shim.mjs"`) give what they
give today.

**When no signal is sure**, the map does what it does today: the folder rule over the files with
no Worker, else all candidates. The relation stays exact (D45, D136): `main` is data. No new
entry. **Known limit:** one file with two Workers (a different `main` in an environment) gives
the candidates of the whole file to both.

**Facts and data.** A new reader fact (03a, not map data): `WorkerMainFact { file, main, place }`
for each scope with a `main`. `served.rs` already computes the mains (`mains()`). The core gives
the join the same `Parts` as `runs.rs`. In the map data only relations change (fewer wrong
lines). `format` stays 4. The committed map changes only the pages with a changed relation. No
page or snapshot change.

# #14: a binding name in a string constant

The argument of a binding method (04c), after one `&` is removed, gives a name when it is a
**string constant**:

1. The argument is a path P. Resolve P by the rules of 04c (alias table, `self`, `super`,
   `crate`, a crate name, edition 2015). The names before the last name must name a module X,
   and the walk must not stop early. For a path of one name, X is the module M of the call, or
   the target of a `use` alias (`use crate::config::FILES;` gives X = `config` and `FILES`).
2. X has `const N: &str = "<text>";` or `static N: &str = "<text>";` (any lifetime; a normal or
   raw string literal) in its code, as 04c defines it: also inside function bodies, not inside
   an inner `mod`, never in a test item.
3. All such items of N in X have **one** text. Then the name is that text, and the fact is the
   same as for a literal: exact, `fact: "binding"`. The `place` is the line of the first token of
   the argument, in the file of the call.
4. X can be in another crate of the repository (by a crate name). A re-export is not followed
   (D132).
5. Else no fact, and the entry: two texts for N (two `cfg` versions), `concat!`, a `String`, a
   local `let`, a field, a call, an associated constant (`Self::DB`), a name of a re-export.

The entry text becomes `binding names that are not a string literal or a string constant`. Each
`const` and `static` item takes one step of the budget of paths (04c, D163).

**Code and data.** `code.rs`: `BindingCall.name` becomes `Literal(text)`, `Path(CodePath)` or
`Other`; `ScopeCode` gets `strings: Vec<(name, text)>`. `uses.rs`: one pass builds the strings of
each module of each target, then the calls resolve. `lookup.rs` gets one function: the module of
the prefix of a path, with its last name. Map data: new relations and the new entry text.
`format` stays 4. No page or snapshot change.

# #15: the routes of worker::Router

**The pattern `worker-router`.** Needs `worker`. Gives entry points of the interface `rest`. It
changes D129 and D106. **Matches:** a chain of method calls whose first receiver is a call whose
path ends with `Router::new` (no argument) or `Router::with_data` (one argument). Each method
call of the chain with **two arguments** and a name of the table gives one route. Each other call
(`.run(req, env)`, `.await`) is skipped. An axum chain (`.route(...)`) never matches.

| Method names | Word |
| --- | --- |
| `get`, `post`, `put`, `patch`, `delete`, `head`, `options`, `connect`, `trace`, each also with `_async` | the name in capitals, without `_async` |
| `on`, `on_async`, `or_else_any_method`, `or_else_any_method_async` | `ANY` |

**Label:** `<WORD> <path>`, the path exactly as written (`/items/:id`, `/files/*path`).
**Place:** the line of the path literal. **Does not match:** a path that is not a string literal
gives the entry `worker::Router routes that are not a string literal` (the line of the method
name). A router that a variable or a function holds between two statements, a router passed to a
function, or a route in a macro: the fixed entry `worker::Router routes that are not in one chain
from Router::new` replaces `routes of worker::Router` (when a crate uses `worker`).

**The owner: the module of the handler.** The second argument is the handler. When it is a path
that resolves (04c, D132) to a module part of the same crate, that module owns the route. Else
the part of the call owns it, as for each pattern: a closure, a function of the same module, a
function in another crate (its `path` fact already gives a line), a re-export. Reason: 22c puts a
route on the part of its handler (a route file). The route sits on the card of the module that
answers it, and the line from a website (D310) reaches that module, because the routes of a
server are the `rest` entry points of the parts inside it. The matcher of 22c already knows `:x`
and `*x`. The owner is **approximate**, as a `path` fact: a re-export moves it. The pattern gives
the handler path with each item; the reader settles the owner in the relations step, where the
lookup of all modules exists.

**Data.** New entry points (`pattern: "worker-router"`); `pattern` is an open identifier (03c),
so `format` stays 4. The fixed entry text changes in each map with a `worker` crate. No page or
snapshot change: the card already lists `rest` entry points.

# #16: the binary of a crate with a library

1. **A binary part** for each `bin` target that counts (02d rule 1) in a crate that **also has a
   library target**. A crate with no library is the binary itself, as today.
2. Kind `binary`, role Inside, word `binary`, no output. The list of kinds is open (02c), so the
   page needs no code.
3. **Stable name** `binary:<path of the root file>`, the form `later-name` of D218 (the key is a
   path): `binary:src/main.rs`, `binary:src/bin/shop-migrate.rs`. No grammar change.
4. **Label** the target name. **Parent** the crate. **Own file** the root file (the crate no
   longer owns it). **Place** the root file. **Description** the `//!` of the root file.
5. **Page path**: the folder of the page of the crate, `/binary-`, E(target name), `.md`
   (D369, which changes the `bin-` of this point: the core names no kind, D204; the rule comes
   from the data: a part whose key is a path below a parent whose key is not a path gets kind
   `-` E(label)). A module name is an identifier with no `-`, so `binary-plan.md` never meets
   the page `plan.md` of a module `plan` (the case of `rust-lib-and-bins`).
6. The modules of a binary (`mod commands;` in `main.rs`) keep their names and their parent, the
   crate: a module can belong to the library and to a binary (02d rule 5), and it cannot have two
   parents.
7. **Relations:** in 04c step 4, `from` is the binary part when M is the root of its target. So
   containment (D132) keeps the lines to the modules of the library and of the binary. A path to
   the root of the library (`my_crate::run`) goes to the crate, which contains the binary: no
   line. The facts stay `use-line` and `path`, approximate (D48).
8. Entry points, binding names, variables and addresses in the root file now belong to the binary
   part (the owner by place).

**Data.** New parts and relations; `format` stays 4. The committed map gets `binary-<name>.md` pages (D369),
and the `Inside` count of the crate grows. The map of this repository changes:
`binary:src/main.rs` of the crate `ikarita`, with lines to `parse_child` and the other modules
that `main.rs` names. No page or snapshot change.

# Proposed decisions

| # | Date | Decision |
| --- | --- | --- |
| D361 | 2026-12-19 | **The join connects a Wrangler file to the App of its `main`** (it changes D136 and 07e step 4). The Worker of a Wrangler file is the part that owns `main`, else the App above its folder, as for a job (D281). A top part uses the Wrangler files whose Worker it is; the folder rule stays only for a file with no Worker; else all candidates (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D362 | 2026-12-19 | **`build.command`, the `worker` dependency and "one Worker crate" connect no Wrangler file to a crate.** A command is not data (D227), the dependency names no file, and one Worker crate is approximate. `main` is enough, because `worker-build` writes into the crate folder (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D363 | 2026-12-19 | **A binding name in a string constant joins as a literal** (it changes 04c). The path resolves by its text to a module with `const` or `static` `&str` items of that name with one text; also through a `use` and in another crate; never through a re-export. Else the entry `binding names that are not a string literal or a string constant` (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D364 | 2026-12-19 | **The pattern `worker-router` reads the routes of `worker::Router`** (it changes D129 and D106): each call of the table with two arguments, in one chain from `Router::new` or `Router::with_data`; label `<METHOD> <path>`; interface `rest`. A route outside one chain gives the fixed entry `worker::Router routes that are not in one chain from Router::new` (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D365 | 2026-12-19 | **A route of `worker::Router` belongs to the module of its handler** when the handler path resolves to a module of the same crate; else to the part of the call. This is approximate, as a path (D132). The line from a website (D310) then reaches the handler (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D366 | 2026-12-19 | **Each binary of a crate with a library is a part:** kind `binary`, word `binary`, stable name `binary:<root file>`, label the target name, parent the crate, page `bin-<name>.md` in the folder of the crate. Its modules keep their names and their parent (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D367 | 2026-12-19 | **The facts of the root file of a binary come from its binary part** (it changes 04c step 4). So `main.rs` has lines to the modules of the library and of the binary; they stay approximate (D48) (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |
| D368 | 2026-12-19 | **`0.1.0-alpha.11` changes no page code, no snapshot and no `format`.** A new kind and a new pattern are open values; the only new bytes are in the map data (`24a`). Proposed by the lead on 2026-12-19, under the owner's "default to your recommendation and keep going"; the owner has not confirmed it. |

# The examples

Each is a new folder in `testdata/examples/` with `repo/` and `expected/` (03b), and a row in 03d.

**`wrangler-worker-main` (#7).** A workspace `crates/*`. The root `wrangler.jsonc`: `name "app"`,
`main "crates/app-worker/build/index.js"`, `build.command "worker-build --release
crates/app-worker"`, D1 `DB` → `app`. `crates/app-worker` (`cdylib`, `worker`): `src/lib.rs` with
`#[event(fetch)]` and `mod items;`, `src/items.rs` with `env.d1("DB")`. Case E:
`deploy/admin/wrangler.jsonc` with `main "../../crates/admin-worker/build/index.js"`, D1 `DB` →
`admin`, and `crates/admin-worker` with `env.d1("DB")`. Case D: `crates/b/wrangler.toml` with
`main "build/worker/shim.mjs"`, D1 `DB` → `b-db`; `crates/b` depends on `crates/lib`, a library
with `env.d1("DB")`. A file with no Worker: `tools/wrangler.toml`, no `main`, D1 `DB` → `loose`.
Expected: `items` → `d1:app`; `admin-worker` → `d1:admin`; `lib` → `d1:b-db` only; no line to
`d1:loose`.

**`rust-binding-constants` (#14).** One Worker crate; `wrangler.toml` binds D1 `DB`, R2 `FILES`,
KV `CACHE` and queue `JOBS`. `src/lib.rs`: `const DB_BINDING: &str = "DB";` with
`env.d1(DB_BINDING)`, and `static JOBS: &str = "JOBS";` with `env.queue(&JOBS)`. `src/config.rs`:
`pub const FILES` and `pub const CACHE`. `src/files.rs`: `use crate::config::FILES;` with
`env.bucket(FILES)`. `src/cache.rs`: `env.kv(super::config::CACHE)`. `src/bad.rs`, each with the
entry: two `#[cfg]` `const NAME` with different texts; `concat!("D", "B")`; `let name = "DB";
env.d1(name)`; `crate::REEXPORTED` (`lib.rs` has `pub use config::FILES as REEXPORTED;`).

**`rust-pattern-worker-router` (#15).** One Worker crate `items-worker`; `wrangler.toml` with
`assets.directory = "web/dist"`. `src/lib.rs`: `mod items; use items::create;` and in
`#[event(fetch)]`: `Router::new().get_async("/api/items", items::list).post_async("/api/items",
create).get_async("/api/items/:id", items::show).delete("/api/items/:id", |_, _|
Response::empty()).on_async("/health", health).get_async(ITEMS_PATH, items::list).run(req,
env).await`. `src/admin.rs`: `pub fn add(r: Router<()>) -> Router<()> { r.get("/admin", show) }`.
`web/` (a Vite website): `src/app.ts` with `fetch("/api/items")`. Expected: `GET /api/items`, `POST /api/items` and `GET /api/items/:id` on
`module:items-worker::items`; `DELETE /api/items/:id` and `ANY /health` on the crate; the entry
for `ITEMS_PATH`; the fixed entry; a dashed line `web/src/app.ts` → `module:items-worker::items`.

**`rust-binary-uses-library` (#16).** One crate `tool`: `src/lib.rs` with `pub mod server;
pub mod store; pub fn run() {}`; `src/main.rs` with `//! Starts the tool.`, `mod args;`,
`use tool::server;`, `tool::store::open()`, `args::parse()` and `tool::run()`;
`src/bin/repair.rs` with no `//!` and `use tool::store;`. Expected: `binary:src/main.rs` (label
`tool`) → `module:tool::server`, `module:tool::store`, `module:tool::args`;
`binary:src/bin/repair.rs` → `module:tool::store`; no line for `tool::run()`; the pages
`crate/tool/binary-tool.md` and `crate/tool/binary-repair.md` (D369).

**Examples that change** (each expected file is made again and read): `rust-pattern-worker-event`
(`NAMESPACE` now joins; `GET /stock/:product` and `POST /stock` on the crate); the 16 expected maps
with the text `routes of worker::Router` (among them `example-shop`, `example-fleet`,
`jobs-wrangler`, `addresses-rust`); the crates with a library and a binary (`rust-lib-and-bins`,
`rust-one-crate`, `rust-uses`, `rust-outputs`, `rust-syntax-error`, `committed-map-names`, and
`shop-admin` in `example-shop` and `example-shop-before`); `docs/ikarita/` of this repository.

# The tests

- **#7 (core):** the join for each example of 07e and for: a file by `main`, a sibling folder, a
  library of one Worker, a file with no `main`, an environment with its own `main`, a `main` with
  no App, no file (all candidates). The targets still run one time for each top part and name
  (`TARGETS_COMPUTED`).
- **#14 (reader):** a literal; a constant of M; a `static`; `&CONST`; a `use` alias; `super::` and
  `crate::`; a constant of another crate; each case of rule 5 (the entry); a constant in a test
  item does not count; the budget counts each `const`; the new text is safe as markdown
  (`not_looked_for_texts`).
- **#15 (pattern):** each method and its word; `_async`; `with_data`; `.run(...).await`; an axum
  chain and a crate with no `worker` (no match); a path that is not a literal; each owner case
  (module path, alias, closure, local function, other crate, re-export); a test item; the budget
  of items; the website line with `:id` and `*path`.
- **#16 (reader, committed map):** a library with `src/main.rs`, with `src/bin/*.rs`, with both,
  and a crate with no library (no binary part); a module shared by the library and a binary; a
  target name with `-`; `binary-<name>.md` (D369) next to a module page of the same name; a clap root in
  `main.rs`; `check` with a base commit when a touched binary has no `//!` (D342).
- **Size:** the tests of `example-fleet` (D338) and of 180 000 bytes (D360) pass with their limits.

# The order of work

(1) **#14**: reader only, the smallest. (2) **#16**: the kind `binary`, its name and page path;
the largest change of expected maps; before #15, because a route in `main.rs` gets the binary as
its owner. (3) **#15**: the pattern and the owner by handler. (4) **#7**: the Wrangler fact and
the join. One commit for each step, with its example, its expected maps, its spec change (04c,
04d, 02d, 07e, 09a, 03c, 03d) and its decision rows.

# The size

**Page code:** 0 bytes; no new word, view or field. **Map data of `example-fleet`:** the fixed
entry is about 40 bytes longer; `example-fleet` has no crate with a library and a binary, no
constant name and no `worker::Router`. The build measures it against the free bytes of D338
(1 402 before alpha.10). **Code:** about 150 lines in `reader-rust` for #14, 200 for #15 (a new
file `patterns/worker_router.rs`), 120 for #16, 80 in `reader-wrangler` and `core` for #7, plus
the tests. No file goes over 300 lines.

# Open questions (the lead's answers)

The lead took the recommendation of each point on 2026-12-19. Point 1 waits for the owner: the lead closes no issue on GitHub without the owner.


1. **#7 does not reproduce as written.** Close it with a comment that names the cause (#14) and
   D361? **Recommendation:** yes; `wrangler-worker-main` stays as its test.
2. **#16 asks for "an exact line".** A Rust `use` line is approximate (D48). **Recommendation:**
   keep it approximate, as each Rust path; an exact line needs a type-check (D25).
3. **The owner of a route: the handler (D365) or the call?** **Recommendation:** the handler; only
   it gives the line of #15. Axum keeps the owner by place; a later issue can align it.
4. **A crate with only a binary** also drops the lines from its root to its modules.
   **Recommendation:** not in this release; that crate is the binary.
5. **The word `binary`** next to the output `binary`. **Recommendation:** keep it (D242).
6. **A route path in a constant** (`ITEMS_PATH`). **Recommendation:** the entry now; D363 later.
7. **`env.get_binding::<D1Database>("DB")`** is no binding method of 04c. A new issue?  Yes.

# Related

[04c](/spec/04c-rust-relations.md), [04d](/spec/04d-rust-patterns.md), [02d](/spec/02d-stable-names.md), [09a](/spec/09a-committed-map.md), [06b](/spec/06b-wrangler-stores.md), [07e](/spec/07e-core-join.md), [21c](/spec/21c-jobs.md), [22c](/spec/22c-website-api-pages.md).
