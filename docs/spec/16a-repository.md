---
type: Spec
title: "ikarita v0 spec — the repository of ikarita: layout and rules of the code"
description: "Specifies the Cargo workspace of ikarita, the crates and their responsibilities, the tree of folders, the view files, the share service, the skill file, the one definition of the name, and the rules of the code: size of a file, Rust, git, systems and libraries."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T08:32:01+09:00" }
---

This file is the first of three files on the repository of ikarita itself:
the repository `github.com/ikarita-dev/ikarita` that holds the code of the
tool, the share service, the view and the skill. It specifies the layout
of the repository, the crates, the one definition of the name, and the
rules of the code.

[The tests and the release](/spec/16b-tests-release.md) specifies the
tests, the CI of the repository and the release.
[The build order](/spec/16c-build-order.md) gives the steps in which an
agent builds v0. This file does not specify the repository that the tool
maps; the other spec files do that.

# The workspace

The repository is one Cargo workspace. All things in it have the licence
`MIT OR Apache-2.0` (D63). A contributor gives their work under the same
licence (D65).

- The root `Cargo.toml` is the workspace and also the package `ikarita`,
  the binary (D62). So `cargo install ikarita` installs the command
  `ikarita` (D108).
- `[workspace] exclude = ["testdata"]`, so that `cargo metadata` reads an
  example repository as a repository of its own
  ([Example repositories](/spec/03b-example-repositories.md)).
- `[workspace.package]` holds `version`, `edition`, `rust-version`,
  `license = "MIT OR Apache-2.0"` and `repository`. Each crate takes them
  with `version.workspace = true` and the same for the others.
- `resolver = "3"`, so that cargo chooses library versions that work with
  `rust-version`.
- A crate of the workspace names another crate of the workspace with
  `path` and an exact version: `ikarita-model = { path = "crates/model",
  version = "=0.1.0" }`. So the published tool always uses the libraries
  of its own version.
- `default-members` holds each crate except `ikarita-share-service`, which
  builds only for WebAssembly. `cargo build` and `cargo test` with no
  option use the default members. A command of the CI never uses
  `--workspace` for a native build.

# The crates

A crate boundary is used where it makes a rule of the spec true by
construction, or where a crate has a second user. Each crate has one
responsibility:

| Crate | Folder | Responsibility | Uses these crates of the workspace |
| --- | --- | --- | --- |
| `ikarita` | `.` | The binary: the arguments, the commands and their output, the messages and the help (`10a`–`10d`), the fixed list of readers, the writing of `docs/ikarita/` with its safety rule (`09a`), the setup, the hooks and the CI job file (`11a`, `11b`), the looks, the compared point and the age of a description (`13a`, `13b`), the snapshot (`14a`), `open`, `skill`, `share` and `unshare` (`14c`) | all except the service |
| `ikarita-model` | `crates/model` | The one definition of the name; the map data and its JSON form (`02a`–`02d`); the types of the reader boundary: `Reader`, `Tree`, `Facts`, `ReaderError`, `CommandRunner` (`03a`) | none |
| `ikarita-reader-rust` | `crates/reader-rust` | The Rust reader and its six patterns (`04a`–`04d`) | model |
| `ikarita-reader-go` | `crates/reader-go` | The Go reader and its three patterns (`05a`–`05c`) | model |
| `ikarita-reader-wrangler` | `crates/reader-wrangler` | The Wrangler reader (`06a`, `06b`) | model |
| `ikarita-core` | `crates/core` | From the facts to the map data, the levels, the change and the impact (`07a`–`07d`); the places (`08a`, `08b`); the bytes of each page of the committed map (`09a`–`09c`). It reads the files of a tree. It writes no file and runs no program. | model |
| `ikarita-exec` | `crates/exec` | The only code that starts an outside program: the `CommandRunner` of `cargo` and `go` (`03e`), `git`, and the program that opens the browser; the time limits of `10a` | model |
| `ikarita-git` | `crates/git` | Each call of `git`, as a typed function (list the files, export a tree, the hooks folder, `log`, `rev-list`, `add`, the replacement of a commit of D120). The tool reads git only with the `git` command. | exec |
| `ikarita-view` | `crates/view` | The view: the HTML, the style and the script of the page, without data (`12a`–`12g`, `14e`); it gives the local page and the files of the service | model |
| `ikarita-share` | `crates/share` | The share format: the API version 1 (routes, headers, codes, limits, the form of an identifier) and the layout `IKS1` of the locked bytes (`14b`, `14d`). With its feature `lock`, also the lock itself. | model |
| `ikarita-share-service` | `share-service` | The share service: one Cloudflare Worker (`14b`, `14e`). Not published. | share |
| `xtask` | `xtask` | The tasks of the repository (below). Not published. | view |

The reasons:

- **One crate for each reader.** The boundary of D76 holds by
  construction: a reader crate depends only on `ikarita-model`, so it
  cannot call the core, git or the pages. Its `clippy.toml` also refuses
  `std::process::Command` and each function of `std::fs` that writes
  (`disallowed-methods`); a reader runs a command only through the
  `CommandRunner` that it gets. A contributor who adds a reader adds one
  crate with its examples and one line in the fixed list
  ([Example repositories](/spec/03b-example-repositories.md)). A change in
  one reader does not build the other readers again, and the three build
  at the same time; the C code of `tree-sitter-go` builds only in its
  crate.
- **The fixed list of readers is in `ikarita`**, in `src/readers.rs`, in
  reader order (`rust`, `go`, `wrangler`). The core gets the list as an
  argument, so it does not depend on a reader.
- **`ikarita-exec` is the only crate that starts a program.** The
  `clippy.toml` of each other crate refuses `std::process::Command`. So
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
  deny.toml             the rules of cargo deny
  .cargo/config.toml    the alias: xtask = "run --package xtask --"
  .go-version           the Go of the tests
  .node-version         the Node.js of the tests of the page and the service
  LICENSE-MIT  LICENSE-APACHE  README.md
  src/                  the binary ikarita
  skill/SKILL.md        the skill text, with the tokens of "The name"
  tests/                the tests of the binary (16b)
    browser/            the tests of the page and of the shared page
  crates/
    model/  reader-rust/  reader-go/  reader-wrangler/
    core/  exec/  git/  share/
    view/
      src/lib.rs        the list of the view files, and their assembly
      files/view.html   the HTML of the page, with tokens
      files/ground.js   the script that sets the ground before the first paint
      files/css/        the style, in files of at most 350 lines
      files/js/         the script, in files of at most 350 lines
  share-service/
    Cargo.toml  wrangler.toml  package.json  package-lock.json
    src/                the Worker
    site/               the sources of the home page and the error pages
    assets/v/<version>/ the view of each released version, never changed
    assets/site/        the files of the home page and the error pages
    tests/              the tests of the service
  xtask/                the tasks of the repository
  testdata/examples/    the example repositories (03b, 03d)
  docs/                 the design record and this spec
  .github/workflows/    ci.yml and release.yml (16b)
```

The files `LICENSE-MIT`, `LICENSE-APACHE` and `README.md` exist. The last
step of the build order adds to `README.md` the sections Install, Use,
How it works, Contribute and Licence.

# The view

The view is the HTML, the style and the script of the interactive page,
without data. The local page and the share service use the same view
(D84).

- The view has no outside library and no package manager (D91). Each file
  in `crates/view/files/` is written for ikarita.
- The script and the style are in several files of at most 350 lines
  each (D119). `crates/view/src/lib.rs` lists them in one fixed order, and
  joins them at build time with `concat!` and `include_str!`. The joined
  script is `"use strict";` and one function that runs at once, with the
  files inside it in the order of the list. A test checks that each file
  of `files/js/` and `files/css/` is in the list exactly one time.
- `view.html` holds the order of the file of
  [The interactive page](/spec/12a-interactive-page.md). It has one token
  on a line of its own at each place where the two forms differ:
  `{{LICENCE}}`, `{{GROUND}}`, `{{STYLE}}`, `{{DATA}}`, `{{SCRIPT}}`.
- The view crate gives two forms:

| Token | The local page (one file, `open`) | The view of the service (`/v/<v>/`) |
| --- | --- | --- |
| `{{LICENCE}}` | the licence line of `12a` | the same line |
| `{{GROUND}}` | `<script>` with the text of `ground.js` | `<script src="/v/<v>/ground.js"></script>` |
| `{{STYLE}}` | `<style>` with the joined style | `<link rel="stylesheet" href="/v/<v>/view.css">` |
| `{{DATA}}` | the data block of `12a`, with the snapshot | nothing |
| `{{SCRIPT}}` | `<script>` with the joined script | `<script src="/v/<v>/view.js"></script>` |

- So the view of the service is four files: `view.html`, `ground.js`,
  `view.css` and `view.js`. It has no inline script and no inline style,
  as the policy of [Sharing: the shared page](/spec/14e-shared-page.md)
  needs.
- The tokens `{{NAME}}` and `{{VERSION}}` can be in each view file. The
  view crate replaces them in both forms ("The name").

The service gets the view of a version from the task `cargo xtask view`,
which writes the four files to `share-service/assets/v/<version>/`, as
[The share service](/spec/14b-share-service.md) says. The release commits that folder
([The tests and the release](/spec/16b-tests-release.md)).

# The share service

- The crate `ikarita-share-service` is a `cdylib` for
  `wasm32-unknown-unknown`, built with `worker-build`, with the `worker`
  crate (D86). Its `wrangler.toml` binds the bucket `SHARES`, the assets
  folder `assets/` as `ASSETS`, the three rate limiting bindings and the
  cron trigger of [The share service](/spec/14b-share-service.md), and
  turns `observability` off.
- `site/` holds the sources of the home page and the error pages, with the
  token `{{NAME}}`. `cargo xtask view` writes them to `assets/site/`.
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
place below takes the name from this definition:

| Place | Form | File that owns it |
| --- | --- | --- |
| The command, its help, `--version`, the prefix `ikarita: ` of each message | `NAME` | `10a` |
| The map folder `docs/ikarita/`, the temporary files `.ikarita-*.tmp` | `docs/<NAME>/` | `09a` |
| The header keys `x-ikarita-format`, `x-ikarita-version` | `x-<NAME>-…` | `09a`, `11b` |
| The attribute file and the merge setting (`merge=ikarita`, `merge.ikarita.name`, `merge.ikarita.driver`) | `<NAME>` | `11a`, `11b` |
| The hook scripts (`# Written by ikarita`, `.before-ikarita`, `IKARITA_HOOK_RUNNING`) | text of the script | `11b` |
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
  text replaces it with `NAME`, and `{{VERSION}}` with the version of the
  tool.
- The task `cargo xtask name` fails when the word `ikarita`, in any case,
  is in a file of the code outside `name.rs`. It does not look at: the
  names of crates in a `Cargo.toml` and in Rust paths (`ikarita_model`),
  `Cargo.lock`, `docs/`, `testdata/`, `share-service/assets/`, the files
  of `tests/` and each file named `tests.rs`, which compare outputs.
- The names of the crates contain the name, because crates.io needs one
  name for each package and D62 names the crate `ikarita`. A new name of
  the product changes them in one mechanical step.

# The rules of the code

- **Size of a file.** No file of the code has more than 350 lines. A file
  can have up to 600 lines only when that is clearly the best for the
  code (D119). Such a file is listed in `xtask/line-exceptions.toml`, with
  its path and one sentence of reason. The task `cargo xtask lines` fails
  for a file over 350 lines that is not listed, for each file over 600
  lines, and for a listed file that has 350 lines or less. It counts each
  file that git tracks with the extension `.rs`, `.js`, `.css`, `.html`,
  `.sh`, `.toml`, `.yml` or `.json`, except `Cargo.lock`, the lock files
  of npm, `testdata/`, `docs/` and `share-service/assets/`.
- **Rust.** Edition 2024. `rust-version = "1.89"`, the first version with
  `std::fs::File::lock` ([Sharing: the commands](/spec/14c-share-commands.md)).
  The minimum applies to the published crates; the service builds with the
  Rust of `rust-toolchain.toml`. `rust-toolchain.toml` pins one stable
  version, with `rustfmt`, `clippy` and the target
  `wasm32-unknown-unknown`.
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

The libraries of the tool and of the service. Each has a licence of the
allowed list of [The reader boundary](/spec/03a-reader-boundary.md). The
licence of the version in `Cargo.lock` counts.

| Library | Crate of ikarita | Work | Licence |
| --- | --- | --- | --- |
| `serde`, `serde_json` | model, readers, ikarita, service | the JSON of `cargo`, `go`, the map data, the cache, the record | `MIT OR Apache-2.0` |
| `syn`, `proc-macro2` | reader-rust | Rust files | `MIT OR Apache-2.0` |
| `toml_edit` | reader-rust, reader-wrangler | TOML with the line of each key | `MIT OR Apache-2.0` |
| `tree-sitter`, `tree-sitter-go` | reader-go | Go files | `MIT` |
| `jsonc-parser` | reader-wrangler | JSON and JSONC with the line of each key | `MIT` |
| `sha2` | core, share, service | the hash of a file, a page name, the delete token | `MIT OR Apache-2.0` |
| `flate2` (back end `miniz_oxide`) | share (`lock`) | raw DEFLATE | `MIT OR Apache-2.0` |
| `aes-gcm` | share (`lock`) | AES-256-GCM | `Apache-2.0 OR MIT` |
| `getrandom` | share, ikarita, service (`wasm_js`) | the key, the nonce, the token, the identifier, temporary names | `MIT OR Apache-2.0` |
| `base64` | share, service | base64url | `MIT OR Apache-2.0` |
| `ureq`, `rustls` (provider `ring`), `rustls-platform-verifier` | ikarita | the HTTP client of `share` and `unshare` | see `14c` |
| `signal-hook` | ikarita | the cleanup on `SIGINT`, `SIGTERM` and `SIGHUP` | `MIT OR Apache-2.0` |
| `yaml-rust2` | ikarita | the header of a `SKILL.md` that is there (`15`) | `MIT OR Apache-2.0` |
| `worker`, `worker-build` | service | the Worker | `Apache-2.0` |

- The tool parses its arguments with its own code, because the help texts
  and the usage errors of `10a` are exact. It formats a date with its own
  code. It has no other library.
- **A new library** needs a licence of the allowed list, a reason that the
  code of ikarita cannot meet in a small file, and a line in this table.
  `cargo deny check` in CI refuses each other licence, each source that is
  not crates.io, and each library with a security advisory
  ([The tests and the release](/spec/16b-tests-release.md)). A licence
  that is not in the list needs a decision of the owner.
- **No library inside the page** (D91). The view has no outside script,
  no outside style and no package of npm. The Node.js packages of the
  repository (`wrangler`, Playwright) are tools of the tests and of the
  deployment; they are never in a page or in the binary.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D30, D62 | The name in one place; The workspace |
| D56, D75 | The crates (Rust; the readers inside the binary) |
| D63, D65 | The workspace; The crates (licence files) |
| D74, D76 | The crates (one crate for each reader, its boundary) |
| D77 | The tree of folders (`testdata/examples/`) |
| D84 | The view |
| D86, D87 | The share service |
| D91 | The view; The libraries |
| D105 | The introduction (the place of this file) |
| D108 | The rules of the code (systems); The workspace (`cargo install`) |
| D119 | The view; The rules of the code (size of a file) |

# Related

- [The tests and the release](/spec/16b-tests-release.md)
- [The build order](/spec/16c-build-order.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The command runner](/spec/03e-command-runner.md)
- [The interactive page](/spec/12a-interactive-page.md)
- [The share service](/spec/14b-share-service.md)
- [Sharing: the lock](/spec/14d-share-lock.md)
- [Sharing: the shared page](/spec/14e-shared-page.md)
- [The skill](/spec/15-skill.md)
