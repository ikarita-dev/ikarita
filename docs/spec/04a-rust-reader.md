---
type: Spec
title: "ikarita v0 spec — the Rust reader: files, cargo, crates and tags"
description: "How the Rust reader of ikarita v0 finds the Cargo packages, runs cargo, makes the crate parts with their outputs and tags, keeps its output the same on each computer, and which example repositories it needs."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T14:04:18+09:00" }
---

This file is the first of four files on the Rust reader. It specifies the
rules for the whole reader, how it finds the Cargo packages, the call of
`cargo`, the crate parts, their outputs and tags, the order of the facts,
and the example repositories. The other three files specify
[the modules and descriptions](/spec/04b-rust-modules.md),
[the relations](/spec/04c-rust-relations.md) and
[the entry-point patterns](/spec/04d-rust-patterns.md).

These files do not specify the reader boundary, the shape of a fact or the
format of the map data. [The reader boundary](/spec/03a-reader-boundary.md),
[the parts](/spec/02a-parts.md),
[the content of a part](/spec/02b-part-content.md),
[the map data](/spec/02c-map-data.md) and
[the stable names](/spec/02d-stable-names.md) specify them. These files
use their names: `PartFact`, `UsesFact`, `EntryPoint`, `Page`, `Place`,
`Span`, `toName`, `ownFiles`, `folder`, `notOwned` and `notLookedFor`.
The core joins, merges, sorts and draws (D76).

# Rules for the whole reader

- The reader reads only the files of the tree that the core gives it. It
  reads no file outside the root folder of the tree (D59).
- The reader never builds the code, never uses the network and writes no
  file (D59, D76). The only program that it runs is `cargo metadata`.
- The reader needs no configuration file and no setting for a repository
  (D18, D57).
- The reader parses Rust files with the `syn` crate, with the features
  `full`, `parsing` and `visit`, and with `proc-macro2` with the feature
  `span-locations`, so that each syntax item has a line. A parse is a parse
  only: no type-check, no macro expansion, no evaluation of `cfg` (D25).
- A line number starts at 1. A path in a `Place` is relative to the root of
  the tree, with `/` between the names (D28).
- "Byte order" means the order of the UTF-8 bytes of two texts.
- A "test item" is an item that has a `#[cfg(...)]` attribute whose
  condition needs `test` (see "Test modules" in
  [the modules](/spec/04b-rust-modules.md)), or an attribute whose path
  ends with the segment `test` (`#[test]`, `#[tokio::test]`). The reader
  skips each test item and all the code inside it: it gives no part,
  relation, entry point, page or binding from it (D35).

The core gives the reader the root folder of the tree and the list of the
files of the tree, as paths relative to the root, without the files that
git ignores (see [the reader boundary](/spec/03a-reader-boundary.md)). The
list can contain the files of `docs/ikarita/`. The reader reads no
markdown file.

# How the reader finds its files

The reader finds the Cargo packages itself (D18). It runs these steps.

1. A **candidate** is each file with the exact name `Cargo.toml` in the
   list of files, except a file in a skipped path (`testdata`,
   `node_modules`, `target`, `vendor` or a name that starts with `.`; see
   "Skipped folders" in [the reader boundary](/spec/03a-reader-boundary.md))
   and a file with a folder in its path named `tests`, `examples` or
   `benches`, which the Rust reader also skips for its candidates. Reason:
   a package in such a folder is a test, an example, a benchmark, a build
   output or a copy of third-party code, and these are not parts (D35).
   These names do not apply to a module folder (for example `src/tests/`
   of a module `tests`): the rules are in
   [the modules](/spec/04b-rust-modules.md).
2. If there is no candidate, the reader gives no fact and does not run
   `cargo`. The repository has no Rust for ikarita.
3. Sort the candidates by the number of `/` in the path, then by byte
   order. So a workspace root comes before its members in most trees.
4. Start with an empty set "covered".
5. For each candidate C in this order, if C is not in "covered":
   1. Run `cargo metadata` for C (next section).
   2. If the call fails, and the standard error of `cargo` says that C
      "believes it's in a workspace", or a folder above C, inside the
      tree, is the `workspace_root` of a kept workspace whose root
      `Cargo.toml` has a table `[workspace]`, then C is a package that
      this workspace does not include. Skip C and add the entry `Cargo
      packages under a workspace that does not include them`, with the
      place of C (line null) (see [the patterns](/spec/04d-rust-patterns.md)).
      Go to the next candidate. A root package with no `[workspace]` is
      not such a case: a broken `Cargo.toml` under it is step 5.3.
   3. If the call fails for any other reason, the reader fails (see "When
      `cargo metadata` fails").
   4. If `workspace_root` of the result is outside the root of the tree,
      the reader fails with `BrokenManifest { path: C, line: null }` and
      the message `belongs to a Cargo workspace outside the repository`.
      The tool prints the line of
      [The commands: output and messages](/spec/10d-commands-output.md)
      (code `broken-manifest`): `ikarita: <C> belongs to a Cargo workspace
      outside the repository. Run the command in the repository of that
      workspace: one map shows one repository.`
   5. Add to "covered": `<workspace_root>/Cargo.toml`, and the
      `manifest_path` of each package of the result.
   6. If no earlier result has the same `workspace_root`, keep the result
      as one **workspace**.
6. A **crate** is each package of a kept workspace whose `manifest_path`
   is a candidate, and that has at least one target of kind `lib`,
   `rlib`, `dylib`, `cdylib`, `staticlib`, `proc-macro` or `bin`. A
   package with only tests, examples, benchmarks or a build script is not
   a part (D35).

These cases follow from the steps:

| Case in the repository | Result |
| --- | --- |
| A package that is its own root (no `[workspace]` above it in the tree) | One workspace with one package. |
| A workspace root with members (also with globs in `members`) | One call. All members are crates. |
| A virtual manifest (a `[workspace]` with no `[package]`) | One call. Only the members are crates. The root `Cargo.toml` is not a part. |
| Several workspaces in one repository | One call for each workspace. |
| A package in `exclude` of a workspace | Cargo makes it its own root. One more call. |
| A `Cargo.toml` under a workspace that neither lists nor excludes it | Skipped, with an entry of `notLookedFor`. |
| A path dependency inside the workspace folder | Cargo adds it as a member. It is a crate. |
| A package in a folder `examples/` or `tests/`, also as a member | Not a crate. |

# The call of cargo

The reader runs exactly this command, one time for each workspace:

```text
cargo metadata --format-version 1 --no-deps --offline --manifest-path <absolute path of the candidate>
```

- The reader runs it through the `CommandRunner` of the core, with the
  folder of the candidate as the working folder. The runner sets the
  environment variables, the empty standard input and the time limit of
  60 seconds (see [the command runner](/spec/03e-command-runner.md)). The
  reader sets no variable itself.
- The reader reads standard output as JSON, and keeps standard error for
  a message.

Measured with cargo 1.99.1 on macOS, this call builds nothing, uses no
network (a registry or git dependency that is not there gives no error),
and writes no file: no `Cargo.lock`, no `target`, nothing in the Cargo
home folder (D59).

The reader uses only these fields of the result:

| Field | Use |
| --- | --- |
| `workspace_root` | The identity of a workspace. |
| `packages[].name` | The name of a crate. |
| `packages[].manifest_path` | Which `Cargo.toml`, and the folder of the crate. |
| `packages[].description` | The Cargo description (`null` when absent). |
| `packages[].targets[].kind`, `.crate_types`, `.name`, `.src_path`, `.edition` | Targets, outputs, root files, names in the code, the edition. |
| `packages[].dependencies[].name`, `.rename`, `.kind`, `.path` | Relations, tags, names in the code. |

The reader does not use `id`, `resolve`, `target_directory`,
`build_directory`, `version` or `metadata`. Some of them hold absolute
paths of the computer.

Before it makes a path relative, the reader resolves symbolic links in the
root of the tree and in each path from `cargo`, so that `/tmp` and
`/private/tmp` on macOS give the same relative path.

## When cargo is missing

If the runner gives `MissingCommand { command: "cargo" }`, the reader
fails with `MissingCommand { command: "cargo", neededFor: <the first
candidate of step 3> }`, and the tool writes no partial map (D59).
It prints the line of [The commands: output and messages](/spec/10d-commands-output.md)
(code `missing-command`), for example (the path is only an example):

```text
ikarita: the command "cargo" is needed for crates/shop-api/Cargo.toml and was not found. Install Rust from https://rustup.rs, then run the command again.
```

## When cargo metadata fails

If `cargo metadata` stops with a code that is not 0, the reader fails with
`BrokenManifest { path: <the candidate>, line: null, message }`, except in
step 5.2 above. If its output is not valid JSON, or the run passes the
time limit, the reader fails with `CommandFailed` (`command`: `cargo
metadata`; `folder`: the folder of the candidate, relative to the root).
`message` is the standard error of `cargo`, as the runner returns it: the
runner already removed the absolute root of the tree
([the command runner](/spec/03e-command-runner.md)), so the reader does
not do it again. The tool writes
no partial map (D59). It prints the line of
[The commands: output and messages](/spec/10d-commands-output.md) (code
`broken-manifest` or `command-failed`), with the lines of `message` as
detail lines, each indented by two spaces:

```text
ikarita: crates/shop-api/Cargo.toml: "cargo metadata" refused it. Repair the file, then run the command again.
  error: failed to parse manifest at `crates/shop-api/Cargo.toml`
```

How the hook shows a failure is in
[Freshness: the hooks](/spec/11a-freshness-hooks.md).

# Crates

Each crate is one part (D31, D33).

- **Kind:** `crate`.
- **Stable name:** `crate:<crate key>`, for example `crate:shop-api`
  (D34). The crate key is `packages[].name`; when two crates of the
  repository have the same name (possible in two workspaces), it is
  `<name>@<folder of the Cargo.toml>`, for example
  `crate:xtask@tools/release`. [The stable names](/spec/02d-stable-names.md)
  owns this rule.
- **Label:** the package name.
- **Parent:** none (level 1).
- **Targets that count:** the library target (kinds `lib`, `rlib`,
  `dylib`, `cdylib`, `staticlib`, `proc-macro`) and each `bin` target.
  The kinds `test`, `example`, `bench` and `custom-build` do not count: the
  reader does not parse their files (D35).
- **Main target:** the library target. If there is no library target:
  the `bin` target whose `src_path` is `<crate folder>/src/main.rs`; else
  the `bin` target that is first in byte order of `name`
  ([the stable names](/spec/02d-stable-names.md) owns this rule). The
  **main root file** is the `src_path` of the main target.
- **`code`:** `{ path: <main root file>, line: null }` (D28). **`span`:**
  null.
- **Facts:** none.
- **`ownFiles`:** its `Cargo.toml` and the `src_path` of each library and
  `bin` target. **`folder`:** the folder of its `Cargo.toml`. The other
  files of a part are in [the modules](/spec/04b-rust-modules.md).

## The output

The reader gives the outputs of a crate from the Cargo targets and the
Cargo dependencies only (D36). These facts need no build. The reader does
not read a Wrangler file or a `tauri.conf.json`: the Wrangler file belongs
to the Wrangler reader, and readers do not know each other (D78).

A "normal dependency on X" means an entry of `dependencies[]` with
`kind: null` and `name` equal to X (the package name, also when the entry
has a `rename`).

The outputs are machine values (see "Outputs" in
[the parts](/spec/02a-parts.md)).

1. The crate has `worker` when its library target has `cdylib` in
   `crate_types` and it has a normal dependency on `worker`.
2. The crate has `desktop-app` when it has at least one `bin` target and
   a normal dependency on `tauri`.
3. The crate has `library` when it has a library target and it has
   neither `worker` nor `desktop-app` (D128).
4. The crate has `binary` when it has at least one `bin` target and it
   does not have `desktop-app` (D128).
5. `outputs` lists each output that applies, in this fixed order:
   `library`, `binary`, `worker`, `desktop-app`.

Examples: a crate with `src/lib.rs` and `src/main.rs` gives
`["library", "binary"]`. A Worker with `crate-type = ["cdylib", "rlib"]`
gives `["worker"]`. A Tauri app with a library and `src/main.rs` gives
`["desktop-app"]`. A Tauri plugin with no `bin` target gives
`["library"]`.

# Tags

A tag names an important third-party crate (D35). The reader has one fixed
list of crates that say what a part is, in one place in its code (D125):

```text
actix-web askama axum clap diesel reqwest rmcp rocket rusqlite sea-orm sqlx tauri tonic worker
```

1. For each crate of the repository, a tag is each `name` in the list for
   which the crate has a normal dependency (`kind: null`), also when it is
   optional or for one target platform.
2. A tag is the package name exactly as Cargo gives it (`name`, not the
   `rename`). It is not changed.
3. The tags are in byte order, with no duplicates.
4. Only a crate has tags. A module has none.

The rule for a new entry in the list: the crate is a web, interface,
storage or desktop framework, or a network client, and its presence tells a
reader what the part does or offers. A general helper (for example
`serde`, `tokio`, `anyhow`, `tracing`) is not an entry, because almost each
crate has it (D125). A new entry comes with a change of the example repository of
the reader (D77).

# Sameness

The same tree gives the same facts, byte for byte, on each computer (D69,
D72).

- No fact holds an absolute path, the name of a folder outside the tree,
  the `target` folder, a date, the version of `cargo`, `rustc` or `syn`,
  or a value from the environment.
- The order of the output of `cargo` and of a map in memory has no effect.
  The reader gives each list in the order of "The facts" in
  [the reader boundary](/spec/03a-reader-boundary.md). The core sorts each
  list again with the keys of [the map data](/spec/02c-map-data.md).

# The example repositories of this reader

Each is a small, made-up repository with its expected map data (D77, D79).
[Example repositories](/spec/03b-example-repositories.md) specifies their
form, and it and [the smaller examples](/spec/03d-small-examples.md) hold
the complete list. The Rust reader needs these examples of that list:

- `example-shop` and `example-fleet`;
- `rust-one-crate`, `rust-lib-and-bins`, `rust-bin-only`,
  `rust-module-files`, `rust-inline-module`, `rust-cfg-modules`,
  `rust-tests-not-parts`, `rust-workspace`, `rust-same-package-name`,
  `rust-outputs`, `rust-uses`, `rust-descriptions`, `rust-syntax-error`,
  `rust-broken-manifest`;
- `mixed-root-folder` and `mixed-binding-join`;
- one example for each pattern: `rust-pattern-axum-route`,
  `rust-pattern-worker-event`, `rust-pattern-rmcp-tool`,
  `rust-pattern-clap-command`, `rust-pattern-tauri-command`,
  `rust-pattern-askama-template`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D18 | How the reader finds its files |
| D25 | Rules for the whole reader |
| D28 | Rules for the whole reader; Crates (`code`) |
| D31 | Crates |
| D33 | Crates |
| D34 | Crates (stable name) |
| D35 | Rules for the whole reader; How the reader finds its files; Crates; Tags |
| D36 | The output |
| D57 | Rules for the whole reader |
| D59 | Rules for the whole reader; The call of cargo; When cargo is missing; When cargo metadata fails |
| D69 | Sameness |
| D72 | Sameness |
| D76 | Rules for the whole reader |
| D77 | Tags; The example repositories of this reader |
| D78 | The output |
| D79 | The example repositories of this reader |
| D125 | Tags |
| D128 | The output |

# Related

- [The parts](/spec/02a-parts.md)
- [The content of a part](/spec/02b-part-content.md)
- [The map data](/spec/02c-map-data.md)
- [The stable names](/spec/02d-stable-names.md)
- [The reader boundary](/spec/03a-reader-boundary.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The Rust reader: modules](/spec/04b-rust-modules.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [The Rust reader: patterns](/spec/04d-rust-patterns.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The command runner](/spec/03e-command-runner.md)
- [The commands: output and messages](/spec/10d-commands-output.md)
- [Freshness: the hooks](/spec/11a-freshness-hooks.md)
