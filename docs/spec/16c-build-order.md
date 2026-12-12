---
type: Spec
title: "ikarita v0 spec — the build order"
description: "Gives the order in which an agent builds ikarita v0, as steps that can become tickets: for each step the spec files that it implements, what it needs first, its acceptance criteria and the checks that a machine can run."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T08:19:10+09:00" }
---

This file is the third of three files on the repository of ikarita. It
gives the order in which an agent builds v0: `map` and `check` first, the
share service last (D105). Each step is small enough for one session of
an agent, and has checks that a machine can run. The example repositories
are the main checks (D77).

The layout is in [The repository of ikarita](/spec/16a-repository.md),
and the suites of tests are in
[The tests and the release](/spec/16b-tests-release.md).

# How to use the steps

- Each step can become one ticket. A step starts only when each step in
  its line "Needs" is done.
- "Done" means: each check of the step passes in CI, the earlier checks
  still pass, and the rules of the code of `16a` hold (no file over 350
  lines, clippy with no warning, the name in one place).
- A step builds only what its spec files say. A thing of
  [After v0](/spec/17-after-v0.md) is never built.
- When a step finds that two spec files do not agree, it stops and asks.
  It does not choose.
- The words of the spec are in [The words](/spec/01b-words.md).

# The steps

## 1. The workspace

- **Spec files:** `16a`, `16b` (CI).
- **Needs:** nothing.
- **Acceptance:** the workspace with each crate of `16a` as an empty
  library; `rust-toolchain.toml`, `deny.toml`, `.cargo/config.toml`,
  `.go-version`, `.node-version`; the tasks `lines` and `name`; the name
  in `crates/model/src/name.rs`; the job `lint` and the job `test` of
  `ci.yml`.
- **Checks:** CI is green. A test file of 351 lines makes
  `cargo xtask lines` fail; the word `ikarita` in a Rust string makes
  `cargo xtask name` fail.

## 2. The model

- **Spec files:** `02a`–`02d`, the types of `03a`.
- **Needs:** 1.
- **Acceptance:** the types of the map data, its JSON writer and reader,
  the grammar of the stable names, the types of the reader boundary.
- **Checks:** unit tests: the example of `02c` is written byte for byte,
  read back and written again with the same bytes; each case of the
  grammar of `02d`; each rule of escape of `02c`.

## 3. The command runner

- **Spec files:** `03e`, `03a` (outside commands), the time limits of
  `10a`.
- **Needs:** 2.
- **Acceptance:** `ikarita-exec` with the `CommandRunner` for `cargo` and
  `go`, and the general runner with a time limit.
- **Checks:** unit tests with fake programs on the `PATH`: the
  environment of `03e`, an argument that is not permitted, a missing
  command (`MissingCommand`), the time limit (`CommandFailed`), the
  removal of the root folder from a message.

## 4. The core: from the facts to the map data

- **Spec files:** `07a` (without the join), `02b` (the files of a part),
  `03b` (how the test compares).
- **Needs:** 2.
- **Acceptance:** the run of the readers, the check of the facts, the
  merge of the relations, the descriptions, the files and their hashes,
  `notLookedFor`, the sort; the test harness of `tests/examples.rs` for
  `expected/map.json` and `expected/error.txt`.
- **Checks:** unit tests with facts made in the test: each rule of the
  merge, the owner of a file, the hash of a span, each internal error of
  the check of the facts, `NothingToMap`.

## 5. The Rust reader: crates and modules

- **Spec files:** `04a`, `04b`.
- **Needs:** 3, 4.
- **Acceptance:** the crates, the outputs, the tags, the module tree, the
  descriptions, the files, the token scan of a file with a syntax error.
- **Checks:** the examples `rust-one-crate`, `rust-lib-and-bins`,
  `rust-bin-only`, `rust-module-files`, `rust-inline-module`,
  `rust-cfg-modules`, `rust-tests-not-parts`, `rust-workspace`,
  `rust-same-package-name`, `rust-outputs`, `rust-descriptions`,
  `rust-syntax-error`, `rust-broken-manifest`; the test with no `cargo`.

## 6. The Rust reader: relations

- **Spec files:** `04c`.
- **Needs:** 5.
- **Checks:** the example `rust-uses`; the relations of the crates of
  `example-shop` (its `map.json` without the Go module, the data stores
  and the entry points can wait for steps 7–9).

## 7. The Go reader

- **Spec files:** `05a`, `05b`.
- **Needs:** 4.
- **Checks:** the examples `go-root-module`, `go-nested-modules`,
  `go-test-only-package`, `go-descriptions`, `go-broken-manifest`,
  `go-build-constraints`, `go-skipped-folders`, `go-imports`,
  `go-syntax-error`, `go-two-package-names`, `go-module-no-packages`,
  `go-tags`; the test with no `go`.

## 8. The Wrangler reader and the join

- **Spec files:** `06a`, `06b`, `07a` (the join by a shared name).
- **Needs:** 6.
- **Checks:** each example `wrangler-*`; `mixed-root-folder`,
  `mixed-binding-join`.

## 9. The patterns

- **Spec files:** `03c`, `04d`, `05c`.
- **Needs:** 6, 7.
- **Checks:** each example `rust-pattern-*` and `go-pattern-*`; the
  complete `map.json` of `example-shop`, `example-shop-before` and
  `example-fleet`; the time of `example-fleet` (`16b`).

## 10. Levels, change and impact

- **Spec files:** `07b`, `07c`, `07d`.
- **Needs:** 8, 9.
- **Checks:** `expected/change.json` of `example-shop` against
  `example-shop-before`, and each case of the tests of `07c`; the impact
  table of `07d` and its other cases; the neighbours and the home of
  `07b` on `example-shop`.

## 11. The places

- **Spec files:** `08a`, `08b`.
- **Needs:** 10.
- **Checks:** `expected/places.json` of `example-shop` and
  `example-fleet`, with and without a compared point, and of each
  example `places-*`; the six checks of the tests of `08b`.

## 12. The pages of the committed map

- **Spec files:** `09a`–`09e`.
- **Needs:** 11.
- **Acceptance:** the bytes of each map file, made in memory by
  `ikarita-core`.
- **Checks:** `expected/docs/ikarita/` of each example; the four pages of
  `09d` and `09e` byte for byte; the examples `committed-map-names`,
  `committed-map-descriptions`, `committed-map-limit`; the byte rules and
  the links of `09e`.

## 13. git, map and check

- **Spec files:** `10a`, `10b`, `10d` (map and check), `09a` (the safety
  rule and the writing), `03a` (the list of files of a working folder).
- **Needs:** 12.
- **Acceptance:** `ikarita-git` for the calls that `map` and `check`
  need; the arguments, the help, the streams, the exit codes and the JSON
  of `map` and `check`. The setup of `map` waits for step 14.
- **Checks:** the tests of the commands of `10d` for `map` and `check`;
  the example `committed-map-safety`; the job `git-2.31`. After this step
  ikarita can map a repository and CI can check it (D105).

## 14. Freshness

- **Spec files:** `11a`, `11b`, `10c` (`hook`).
- **Needs:** 13.
- **Acceptance:** the hook scripts, their installation, the repair in
  each clone, the notice for `core.hooksPath` (D121), the merge setting,
  the CI job file, the versions, `ikarita hook <event>`, the replacement
  of a commit (D120), the repair of a conflict (D122).
- **Checks:** the tests of `11b`: each git event, each merge case, each
  git fact, the installation, the setup lines, the CI job file for a Rust,
  a Go and a mixed repository, the versions.

## 15. The skill

- **Spec files:** `15`, `10c` (`skill`).
- **Needs:** 13.
- **Checks:** the eight tests of `15`.

## 16. The compared point and the age of a description

- **Spec files:** `13a`, `13b`.
- **Needs:** 13.
- **Checks:** tests with real git repositories: the looks, the default
  rule after a commit, a merge and a rebase, `--since`, the export of a
  tree with a filter and with Git LFS, the cache, an old tree that cannot
  be read; the age of each description, a description that is not
  committed, the time limit of a git call.

## 17. The interactive page and open

- **Spec files:** `12a`–`12g`, `10c` (`open`), `14a` (the snapshot of a
  local page), `16a` (the view).
- **Needs:** 10, 11, 16.
- **Acceptance:** `ikarita-view` and `ikarita open` with `--out` and
  `--since`.
- **Checks:** the job `browser` in Chromium, Firefox and WebKit with the
  automatic check of `12g` on `example-shop` and `example-fleet`; the
  size and the speed of the page; the tests of the commands of `10d` for
  `open`; the privacy tests 1, 2 and 4 of `14a`.

## 18. The lock

- **Spec files:** `14d`, `14a` (the encoding).
- **Needs:** 17.
- **Checks:** the test vector in Rust (`ikarita-share` with `lock`) and in
  the browser; the other tests of `14d`.

## 19. The share service

- **Spec files:** `14b`, `14e`, `16a` (the service, `cargo xtask view`).
- **Needs:** 18.
- **Checks:** the job `service` with the tests of `14b`; the tests of
  `14e` in the job `browser`; the job `view`.

## 20. share and unshare

- **Spec files:** `14c`, `10c` (`share`, `unshare`), `14a` (the address
  of the service, test 3 and 5).
- **Needs:** 19.
- **Checks:** the tests of `14c` against `wrangler dev`.

## 21. The release

- **Spec files:** `16b` (the release), `16a` (the README).
- **Needs:** each step before.
- **Acceptance:** `release.yml`; the sections of `README.md`.
- **Checks:** `release.yml` runs to the end on a tag of a test version in
  a fork, with a service of its own and with `cargo publish --dry-run` in
  place of step 8; the four binaries run their smoke test.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D77 | The introduction; the checks of each step |
| D105 | The introduction; step 13 (`map` and `check` first); steps 19–20 (the share service last) |
| D120, D121, D122 | Step 14 |

# Related

- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The overview](/spec/01a-overview.md)
- [The words](/spec/01b-words.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [After v0](/spec/17-after-v0.md)
