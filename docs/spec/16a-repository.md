---
type: Spec
title: "ikarita v0 spec — the repository of ikarita: layout and rules of the code"
description: "Specifies the Cargo workspace of ikarita, the crates and their responsibilities, the tree of folders, the view files, the share service, the skill file, the one definition of the name, and the rules of the code: size of a file, Rust, Go, Node.js, git and systems."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-30T02:54:52+09:00" }
---

This file is the first of four files on the repository of ikarita itself:
the repository `github.com/ikarita-dev/ikarita` that holds the code of the
tool, the share service, the view and the skill. It specifies the layout
of the repository, the crates, the one definition of the name, and the
rules of the code.

[The tests and the release](/spec/16b-tests-release.md) specifies the
tests, the CI of the repository and the release.
[The build order](/spec/16c-build-order.md) gives the build steps of v0.
[The repository of ikarita: the libraries](/spec/16d-libraries.md) gives
the libraries, the allowed licences and `deny.toml`. This file does not
specify the repository that the tool maps; the other spec files do that.

# The workspace

The repository is one Cargo workspace. All things in it have the licence
`MIT OR Apache-2.0` (D63). Each contribution has the same licence (D65).

- The root `Cargo.toml` is the workspace and also the package `ikarita`,
  the binary (D62). So `cargo install ikarita` installs the command
  `ikarita` (D108). The package has a library target `src/lib.rs` (the
  list of readers, the messages, the commands) and the binary
  `src/main.rs`, which calls the library; the tests use the library.
- `[workspace] exclude = ["testdata"]`, so that `cargo` never sees an
  example repository as a member of this workspace
  ([Example repositories](/spec/03b-example-repositories.md)).
- `[workspace.package]` holds `version`, `edition`, `rust-version`,
  `license = "MIT OR Apache-2.0"` and `repository`. Each crate takes them
  with `version.workspace = true` and the same for the others, except
  that the service does not take `rust-version`: the minimum Rust applies
  to the published crates only, and the service builds with the Rust of
  `rust-toolchain.toml`.
- `resolver = "3"`: cargo picks libraries that work with `rust-version`.
- A crate of the workspace names another crate of the workspace with
  `path` and an exact version: `ikarita-model = { path = "crates/model",
  version = "=0.1.0" }`. So the published tool always uses the libraries
  of its own version.
- `default-members` holds each crate except `ikarita-share-service`, which
  builds only for WebAssembly. `cargo build` and `cargo test` with no
  option use the default members. A command of the CI never uses
  `--workspace` for a native build, except with
  `--exclude ikarita-share-service --exclude xtask`
  ([The tests and the release](/spec/16b-tests-release.md)).

# The crates

A crate boundary is used where it makes a rule of the spec true by
construction, or where a crate has a second user. Each crate has one
responsibility (D152):

| Crate | Folder | Responsibility | Uses these crates of the workspace |
| --- | --- | --- | --- |
| `ikarita` | `.` | The binary: the arguments, the commands and their output, the messages and the help (`10a`–`10d`), the fixed list of readers, the writing of `docs/ikarita/` with its safety rule (`09a`), the setup, the hooks and the CI job file (`11a`, `11b`), the looks, the compared point and the age of a description (`13a`, `13b`), the snapshot (`14a`), `open`, `skill`, `share` and `unshare` (`14c`) | all except the service |
| `ikarita-model` | `crates/model` | The one definition of the name; the map data and its JSON form (`02a`–`02d`); the types of the reader boundary: `Reader`, `Tree`, `Facts`, `ReaderError`, `CommandRunner` (`03a`) | none |
| `ikarita-reader-rust` | `crates/reader-rust` | The Rust reader and its six patterns (`04a`–`04d`) | model |
| `ikarita-reader-go` | `crates/reader-go` | The Go reader and its three patterns (`05a`–`05c`) | model |
| `ikarita-jsonc` | `crates/jsonc` | The parser of JSON and JSONC with the line of each key, and its tree of values (`06a`, "The parse"); a second user: the TypeScript and JavaScript reader (`19a`); from the PHP reader (31e, D586) also the YAML subset and the plural rules | none |
| `ikarita-reader-wrangler` | `crates/reader-wrangler` | The Wrangler reader (`06a`, `06b`) | model, jsonc |
| `ikarita-reader-js` | `crates/reader-js` | The TypeScript and JavaScript reader (`19a`–`19d`) | model, jsonc |
| `ikarita-reader-ruby` | `crates/reader-ruby` | The Ruby reader (`27a`–`27d`) | model, jsonc |
| `ikarita-reader-php` | `crates/reader-php` | The PHP reader (`31a`–`31f`) | model, jsonc |
| `ikarita-reader-python` | `crates/reader-python` | The Python reader (`32a`–`32g`) | model |
| `ikarita-core` | `crates/core` | From the facts to the map data, the join, the levels, the change and the impact (`07a`–`07f`); the reference walk of `07d`, only for the tests; the places (`08a`, `08b`); the bytes of each page of the committed map (`09a`–`09c`). It reads the files of a tree. It writes no file and runs no program. It has no `serde`: the JSON of the change data is made in `ikarita`, and the JSON of `expected/impact.json` in the test harness. | model |
| `ikarita-exec` | `crates/exec` | The only code that starts an outside program: the `CommandRunner` of `go` (`03e`), `git`, and the program that opens the browser; the time limits of `10a` | model |
| `ikarita-git` | `crates/git` | Each call of `git`, as a typed function (list the files, the export of a tree of `13a`, the hooks folder, `log`, `rev-list`, `add`, the replacement of a commit of D120). The tool reads git only with the `git` command. | exec |
| `ikarita-view` | `crates/view` | The view: the HTML, the style and the script of the page, without data (`12a`–`12g`, `14e`); it gives the local page and the four files of the view of the service (its module `service`); the test page of the lock (`14d`), only in the tests | model |
| `ikarita-share` | `crates/share` | The share format: the API version 1 (routes, headers, codes, limits, the form of an identifier; its module `api`) and the layout `IKS1` of the locked bytes (`14b`, `14d`). With its feature `lock`, also the lock itself. | model |
| `ikarita-share-service` | `share-service` | The share service: one Cloudflare Worker (`14b`, `14e`). Not published. | share |
| `xtask` | `xtask` | The tasks of the repository (below), a tool of the developers. Not published. | view, core, model |

The reasons:

- **One crate for each reader.** The boundary of D76 holds by
  construction: a reader crate depends only on `ikarita-model`, so it
  cannot call the core, git or the pages. Its `clippy.toml` also refuses
  the type `std::process::Command` (`disallowed-types`) and each function
  of `std::fs` that writes (`disallowed-methods`); a reader runs a command only through the
  `CommandRunner` that it gets. A contributor who adds a reader adds one
  crate with its examples and one line in the fixed list
  ([Example repositories](/spec/03b-example-repositories.md)). A change in
  one reader does not build the other readers again, and the three build
  at the same time; the C code of `tree-sitter-go` builds in one crate.
- **The fixed list of readers is in `ikarita`**, in `src/readers.rs`, in
  reader order (`rust`, `go`, `wrangler`). The core gets the list as an
  argument, so it does not depend on a reader.
- **`ikarita-exec` is the only crate of the tool that starts a program.**
  The `clippy.toml` of each other crate of the tool refuses the type
  `std::process::Command` (`disallowed-types`). `xtask` is a tool of the
  developers, not of the tool: it runs `git` and `cargo`. So
  each outside program gets its time limit and its environment in one
  place, and a test can replace each of them.
- **The service shares only `ikarita-share` with the tool**, not the
  model and not the core. The service never reads a snapshot (D83), so it
  has no code that could read one.
- The interactive page and the committed map are both made from the map
  data in `ikarita-core`, so they cannot disagree.

Each published crate holds the files `LICENSE-MIT` and `LICENSE-APACHE` as
symbolic links to the files at the root, so that `cargo package` puts the
licence texts into each package.

# The tree of folders

```text
ikarita/
  Cargo.toml            the workspace, and the package ikarita
  Cargo.lock
  rust-toolchain.toml   the Rust of the developers and of CI
  deny.toml             the rules of cargo deny (16d)
  .cargo/config.toml    the alias: xtask = "run --package xtask --"
  .go-version           the Go of the tests and of CI
  .node-version         the Node.js of the tests of the page and the service
  LICENSE-MIT  LICENSE-APACHE  README.md  crates-io.md
  SECURITY.md           how to report a vulnerability privately
  src/                  lib.rs (the library) and main.rs (the binary)
  skill/SKILL.md        the skill text, with the tokens of "The name"
  tests/                the tests of the binary (16b)
    share.rs  share/    the tests of the share service against wrangler dev
    browser/            the tests of the page and of the shared page
  crates/
    model/  jsonc/  reader-rust/  reader-go/  reader-wrangler/  reader-js/
    reader-ruby/  reader-php/  reader-python/
    core/  exec/  git/
    share/
      testdata/lock-vector.json  the test vector of the lock (14d)
      examples/lock.rs  the lock of the tool for the browser test (14d)
    view/
      src/lib.rs        the list of the view files, and their assembly
      src/service.rs    the six files of the view of the service
      src/phone.rs      the layout of a narrow screen, and its loader (12h)
      files/view.html   the HTML of the page, with tokens
      files/ground.js   the script that sets the ground before the first paint
      files/css/        the style, in files of at most 350 lines
      files/js/         the script, in files of at most 350 lines
      test-page/lock.html  the test page of the lock (14d), only for the tests
  share-service/
    Cargo.toml  wrangler.toml  package.json  package-lock.json
    src/                the Worker, and its unit tests (*_tests.rs)
    site/               the sources of the site: the pages, the guide, the fonts, the pictures
    assets/v/<version>/ the view of each released version, never changed
    assets/site/        the files of the site
  xtask/                the tasks of the repository
  testdata/examples/    the example repositories (03b, 03d)
  docs/                 the design record and this spec
  .github/workflows/    ci.yml and release.yml (16b)
  .github/release/      the scripts of the jobs prepare and service of release.yml (16b)
```

The files `LICENSE-MIT`, `LICENSE-APACHE`, `README.md` and
`SECURITY.md` exist. `SECURITY.md` is not in a package: the README links
to it on GitHub. The last step of the build order adds to `README.md`
the sections Install, Use, How it works, Contribute and Licence.

`crates-io.md` is the page of the crate `ikarita` on crates.io (D159):
`readme` and `include` of the root `Cargo.toml`. crates.io shows a front
matter as a large heading, so it is `README.md` without its front matter
(the first line `---` to the next line `---`, and one blank line after
it), with no OKF front matter. `cargo xtask readme` fails when it is
different or `README.md` has no front matter, and names the repair
`cargo xtask readme --write`, which writes it.

`cargo xtask docs --write` writes the help of each command, from the
program of the checkout, into the page Commands of the Docs (39a). The
test `tests/site.rs` fails when the page is old.

`build.rs` of the root package marks a release build: the `cfg`
`release_build` when the folder of the package has `Cargo.toml.orig`
(each package that cargo makes has it) or when
`<NAME>_RELEASE_VERSION` is the version of the package; it is in
`include` (D161, [Freshness: the CI job and the versions](/spec/11c-freshness-ci.md),
"The builds"). `cargo xtask mark` fails when git tracks a file named
`Cargo.toml.orig` outside `testdata/` (the examples copy registry
packages, which have it), because such a file would make each build of a
clone a release build.

# The view

The view is the HTML, the style and the script of the interactive page,
without data. The local page and the share service use the same source
files of one view (D84, D335).

- The view has no outside library and no package manager (D91). Each file
  in `crates/view/files/` is written for ikarita.
- The script and the style are in several files of at most 350 lines
  each (D119). `crates/view/src/lib.rs` lists them in one fixed order, and
  joins them at build time with `concat!` and `include_str!`. The joined
  script of the view of the service is `"use strict";` and one function that
  runs at once, with the files inside it in the order of the list. A page of
  the tool has two joined scripts, each with `"use strict";`: the later code
  (`FILES` in `later.rs`), and then the other files with the start (D1142,
  [12g](/spec/12g-page-grounds-tests.md)). A test checks that each file
  of `files/js/` and `files/css/` is in the list exactly one time.
- The source keeps its comments. Each delivery, and the files that only the
  local server sends, leave out the complete comment lines (D785). A
  comment after code on its line stays, and no name, indent or other line
  changes. A test compares each token of the source with the delivery.
- Each of the three deliveries holds only the script files that it can
  run (D335). `lib.rs` names the files that each mode leaves out:

| Mode | The delivery | The script files that it leaves out |
| --- | --- | --- |
| `local` | the local page of `open`, with a share service | `copy.js`, `unlock.js`, `shared.js` |
| `file` | the page of `open --out`, with no share service | `lock.js`, `unlock.js`, `shared.js`, `sendshare.js` |
| `shared` | the view of the service: a shared link, and the live map of the site with its data block | `start.js`, `sendshare.js` |

- So `main.js` calls one `startPage` (in `start.js` or `shared.js`) and
  one `startShare` (in `sendshare.js` or `copy.js`), and each delivery
  holds one file that defines each. Both forms of `startPage` start from
  the data block when the page has one (`startData` of `data.js`); only
  the one of `shared.js` reads a shared link when it has none. A test fails when the code of a mode
  names a function or a constant that only a file that it leaves out
  defines. `lock.js` holds what the lock of `Share` and the unlock both
  use: the layout of a locked snapshot, its stream and the route of the
  shares.
- `view.html` holds the order of the file of
  [The interactive page](/spec/12a-interactive-page.md). It has one token
  on a line of its own at each place where the two forms differ:
  `{{LICENCE}}`, `{{POLICY}}`, `{{GROUND}}`, `{{STYLE}}`, `{{DATA}}`,
  `{{SCRIPT}}`.
- The view crate gives two forms:

| Token | The local page (one file, `open`) | The view of the service (`/v/<v>/`) |
| --- | --- | --- |
| `{{LICENCE}}` | the licence line of `12a` | the same line |
| `{{POLICY}}` | the `<meta>` of the content policy of `12g`, with the hash of each inline block | nothing: the service sends its policy as a header (`14e`) |
| `{{GROUND}}` | `<script>` with the text of `ground.js` | `<script src="/v/<v>/ground.js"></script>` |
| `{{STYLE}}` | `<style>` with the joined style | `<link rel="stylesheet" href="/v/<v>/view.css">` |
| `{{DATA}}` | the data block of `12a`, with the snapshot | nothing |
| `{{SCRIPT}}` | the block of the later code, then `<script>` with the other files of the mode `local` or `file` | `<script src="/v/<v>/view.js"></script>`, the joined script of the mode `shared` |

- So the view of the service is six files: `view.html`, `ground.js`,
  `view.css`, `view.js`, `phone.css` and `phone.js`. `ground.js` also has
  the loader of the last two ([12h](/spec/12h-page-narrow.md)). It has no inline script and no inline style,
  as the policy of [Sharing: the shared page](/spec/14e-shared-page.md)
  needs.
- The tokens `{{NAME}}` and `{{VERSION}}` can be in each view file. The
  view crate replaces them in both forms ("The name").

The service gets the view of a version from the task `cargo xtask view`,
which writes the six files to `share-service/assets/v/<version>/`, as
[The share service](/spec/14b-share-service.md) says. The release commits that folder
([The tests and the release](/spec/16b-tests-release.md)).

# The share service

- The crate `ikarita-share-service` is a `cdylib` for
  `wasm32-unknown-unknown`, built with `worker-build`, with the `worker`
  crate (D86). Its `wrangler.toml` binds the bucket `SHARES`, the assets
  folder `assets/` as `ASSETS` (with `[assets] run_worker_first = true`
  and `html_handling = "none"`), the three rate limiting bindings and the
  cron trigger of [The share service](/spec/14b-share-service.md), sets
  `REPORT_ADDRESS`, sets `TEST_NOW_OFFSET` only in `[env.test]`, and
  turns `observability` off.
- The service has no `share-service/.cargo/config.toml`: `getrandom` 0.4
  selects its `wasm_js` back end with its crate feature alone, with no
  `rustflags` ([The share service](/spec/14b-share-service.md)).
- `wrangler.toml` writes the bindings and the variables again in
  `[env.test]`, because Wrangler gives an environment the assets and the
  triggers but not the bindings and the variables. It names no account,
  no route and no domain.
- `site/` holds the sources of the site (D180), with the token `{{NAME}}`;
  its pictures and `example/next.json` and `example/rails.json` come from
  `tests/browser/pictures/make.js` (D182). `cargo xtask view` writes them to `assets/site/`
  ([Sharing: the shared page](/spec/14e-shared-page.md), "The pages of the
  service").
- The task `view`: `cargo xtask view <version> [--out <folder>]` writes
  `v/<version>/` (the six files of the view) and `site/` under
  `share-service/assets/`, or under `<folder>`; the tests write their
  assets to a temporary folder with `--out`, so that no test writes into
  the repository. It refuses each version that is not the version of the
  build (the version of the workspace): the view of an older version is
  never changed (D84). `cargo xtask view --check <version>` fails when a
  file of `share-service/assets/v/<version>/` or of
  `share-service/assets/site/` is missing, has other bytes than the task
  writes from the view crate and from the sources of `site/`, or is not a
  file that the task writes there (the job `view`, and the job `prepare`
  of the release). A missing folder gives a finding for each of its
  files. So the check also finds a site that is missing, or that is older
  than a change of a source in `site/`.
  `cargo xtask view --check` with no version checks each folder of `assets/v/`:
  a view with a tag is the one of its tag and is never removed, and a view with
  no tag is the one of this build (D84, the job `view` of `16b`).
  Until the release of a version, no folder of `assets/v/` and no
  `assets/site/` is committed.
- `package.json` pins the version of `wrangler`, the only Node.js tool of
  the service. It deploys the service and runs it locally for the tests.
- The service is not published to crates.io. Its code is in this
  repository with the same licence (D87).

# The name in one place

The name "ikarita" is defined one time in the code (D30, D62), in
`crates/model/src/name.rs`:

```rust
#[macro_export]
macro_rules! product_name { () => { "ikarita" } }
pub const NAME: &str = product_name!();
```

The macro lets a constant text include the name with `concat!`. Each
place below takes the name from this definition (D148):

| Place | Form | File that owns it |
| --- | --- | --- |
| The command, its help, `--version`, the prefix `ikarita: ` of each message | `NAME` | `10a` |
| The map folder `docs/ikarita/`, the temporary files `.ikarita-*.tmp` | `docs/<NAME>/` | `09a` |
| The header keys `x-ikarita-format`, `x-ikarita-version` | `x-<NAME>-…` | `09a`, `11b` |
| The attribute file and the merge setting (`merge=ikarita`, `merge.ikarita.name`, `merge.ikarita.driver`, the command `ikarita merge-driver`) | `<NAME>` | `11b`, `11d` |
| The hook scripts (`# Written by ikarita`, `before-ikarita/`, `IKARITA_HOOK_RUNNING`) | text of the script | `11b` |
| The CI job file `.github/workflows/ikarita.yml` and its `IKARITA_VERSION` | text of the file | `11b` |
| The folder of the tool in the git folder (`<git common dir>/ikarita/`, `ikarita-merge`) | `<NAME>` | `11b`, `13a` |
| The cache folder and the data folder of the user | `<NAME>` | `10c`, `14c` |
| The address `https://ikarita.dev` | `concat!("https://", product_name!(), ".dev")` | `14a` |
| The HTTP headers `Ikarita-Version`, `Ikarita-Days`, `Ikarita-Delete-Hash`, `Ikarita-Delete-Token`, `Ikarita-Created`, `Ikarita-Expires` | the name with its first letter in capital | `14b`, `14c` |
| The variable `IKARITA_SHARE_SERVICE` | the name in capitals | `14a` |
| The view: the bar, the title, the data block, the keys of `localStorage` | the token `{{NAME}}` | `12a`–`12g` |
| The skill: its folder, `name`, the mark `ikarita-version`, its text | the token `{{NAME}}` | `15` |
| The pages of the share service | the token `{{NAME}}` | `14e` |

Rules:

- A text file of the code (the view, the skill, the site of the service)
  writes the name only as the token `{{NAME}}`. The code that gives the
  text replaces it with `NAME`, and `{{VERSION}}` with the tool version.
- The task `cargo xtask name` fails when the word `ikarita`, in any case,
  is in a file of the code outside `name.rs`. It scans the files that
  `cargo xtask lines` scans (the same extensions and the same files left
  out). It does not look at: `.github/`, `README.md`, `LICENSE-*`,
  `docs/`, `testdata/`, `Cargo.lock`, each file in a folder named `tests`
  at any depth and each file named `tests.rs` (they compare outputs),
  `share-service/wrangler.toml` and `share-service/assets/` (they must
  hold the name: the Worker, the bucket, the domain, the pages), the
  names of crates in a `Cargo.toml`, and the values of the keys
  `repository` and `homepage` of a `Cargo.toml`. In Rust code and
  comments, a crate name passes in a path (`ikarita_model::NAME`) and
  after `use` or `extern crate` when `;`, ` as ` or the end of the line
  follows it; never inside a string literal.
- The names of the crates contain the name, because crates.io needs one
  name for each package and D62 names the crate `ikarita`. A new name of
  the product changes them in one mechanical step.

# The rules of the code

- **Size of a file.** No file of the code has more than 350 lines. A file
  can have up to 600 lines only when that is clearly the best for the
  code (D119). Such a file is listed in `xtask/line-exceptions.toml`, with
  its path and one sentence of reason. The task `cargo xtask lines` fails
  for a file over 350 lines that is not listed, for each file over 600
  lines, for a listed file that has 350 lines or less, and for a listed
  path that is not a tracked file of the code. It counts each
  file that git tracks with the extension `.rs`, `.js`, `.css`, `.html`,
  `.sh`, `.toml`, `.yml` or `.json`, except `Cargo.lock`, the lock files
  of npm, `testdata/`, `docs/` and `share-service/assets/`. The tests of
  `lines` and of `name` run each task on a temporary git repository that
  the test makes, with files of known lengths and texts.
- **The task `ci`.** `cargo xtask ci` runs the steps of the jobs `lint`
  and `test` of `ci.yml` in their order, and stops at the first that fails.
  The job `lint` runs on Linux, where code that only a test for macOS uses is
  dead code. So on a Mac the task also runs the same clippy for
  `x86_64-unknown-linux-musl`, with `zig` and `cargo-zigbuild`. It installs
  nothing: when the target or a tool is not there, one line says that the step
  is skipped, and which one is missing. It also runs `cargo xtask view --check`,
  the check of the job `view`.
  The other steps use the newest Rust, which accepts code that the oldest one
  refuses. So the task also runs the command of the job `msrv` with `check` in
  the place of `build`, with the `rust-version` of `Cargo.toml`. A test compares
  the two commands. It needs about 20 seconds the first time, then less than one,
  in the same target folder. When this toolchain is not there, one line says so.
- **Rust.** Edition 2024. `rust-version = "1.89"`, the first version with
  `std::fs::File::lock` ([Sharing: the commands](/spec/14c-share-commands.md)).
  The minimum applies to the published crates; the service builds with the
  Rust of `rust-toolchain.toml`. `rust-toolchain.toml` names
  `channel = "stable"`, with `rustfmt`, `clippy` and the target
  `wasm32-unknown-unknown`; the job `msrv` checks the minimum 1.89.
- **Go and Node.js.** `.go-version` and `.node-version` each hold one
  exact version: the version that the CI jobs use. The builder chooses
  them at build step 1 and records them there. Go must be 1.22 or later;
  Node.js must be an LTS version, 22 or later.
- **Style.** `cargo fmt` with no `rustfmt.toml`. `cargo clippy
  --all-targets -- -D warnings`. No `unsafe` code in a crate of the tool
  (`#![forbid(unsafe_code)]`).
- **Errors.** A function that can fail returns `Result` with a typed
  error. The code never stops with `panic!`, `unwrap` or `expect` on a
  value that comes from the outside (a file, a command, the network, the
  arguments). A panic is a defect.
- **git.** Git 2.31 or later, on the computer that runs the tool
  ([The commands](/spec/10a-commands.md)).
- **Systems.** macOS and Linux (D108), each on x86-64 and on arm64. The
  release has a binary for each of the four targets:
  `aarch64-apple-darwin`, `x86_64-apple-darwin`,
  `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. The Linux
  binaries are static, so they run on each distribution. Windows is after
  v0 (D108).
- **To build from source.** `cargo install ikarita` needs Rust 1.89 or
  later and a C compiler (`tree-sitter-go` and `ring` contain C code).

# The libraries

The libraries of the tool and of the service, the allowed licences and
`deny.toml` are in
[The repository of ikarita: the libraries](/spec/16d-libraries.md).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D30, D62 | The name in one place; The workspace |
| D56, D75 | The crates (Rust; the readers inside the binary) |
| D63, D65 | The workspace; The crates (licence files) |
| D74, D76 | The crates (one crate for each reader, its boundary) |
| D77 | The tree of folders (`testdata/examples/`) |
| D84, D1142 | The view |
| D86, D87 | The share service |
| D91 | The view |
| D105 | The introduction (the place of this file) |
| D108 | The rules of the code (systems); The workspace (`cargo install`) |
| D119 | The view; The rules of the code (size of a file) |
| D148 | The name in one place |
| D152 | The crates (one crate for each reader; the names `ikarita-…`) |
| D159 | The tree of folders (`crates-io.md`, `cargo xtask readme`) |
| D161 | The tree of folders (`build.rs`, `cargo xtask mark`) |

# Related

- [The tests and the release](/spec/16b-tests-release.md)
- [The repository of ikarita: the libraries](/spec/16d-libraries.md)
- [The build order](/spec/16c-build-order.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The command runner](/spec/03e-command-runner.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The share service](/spec/14b-share-service.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The skill](/spec/15-skill.md)
