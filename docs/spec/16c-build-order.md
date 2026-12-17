---
type: Spec
title: "ikarita v0 spec — the build order"
description: "Gives the order in which an agent builds ikarita v0, as steps that can become tickets: for each step the spec files that it implements, what it needs first, its acceptance criteria and the checks that a machine can run."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-18T02:40:00+09:00" }
---

This file is the third of four files on the repository of ikarita. It
gives the order in which an agent builds v0: `map` and `check` first, the
share service last (D105). Each step is small enough for one session of
an agent, and has checks that a machine can run (D152). The example repositories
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
- **The examples and their expected files.** A step writes the files of
  each example repository that it is the first to need, from the facts
  that [The example repository example-shop](/spec/03f-example-shop.md),
  [The smaller examples](/spec/03d-small-examples.md) and
  [The committed map: examples](/spec/09d-committed-map-examples.md)
  give. These facts are binding; each other content is free, but made up.
  The line "Expected files" of a step names the expected files that the
  step adds. The step makes them one time with
  `IKARITA_UPDATE_EXAMPLES=new`, reads each one against the spec, and
  commits them. From then on they are fixed: a later step changes an
  expected file of an earlier step only where the spec of that later step
  says so, or where its spec adds facts to that example (for example
  step 6 adds relations, step 9 the entries of `notLookedFor` of a
  framework). It then runs `IKARITA_UPDATE_EXAMPLES=1`, and the diff
  holds only those facts. The test does not compare an expected file that
  does not exist ([Example repositories](/spec/03b-example-repositories.md)).

# The steps

There are 22 steps (D152, D163). Step 22 was added after the others were
numbered, so it keeps its number and comes after step 18 and before step
19 in the order of the work.

## 1. The workspace

- **Spec files:** `16a`, `16b` (CI).
- **Needs:** nothing.
- **Acceptance:** the workspace with each crate of `16a` as an empty
  library; `rust-toolchain.toml` (`channel = "stable"`); `deny.toml` with
  the licences of [the libraries](/spec/16d-libraries.md);
  `.cargo/config.toml`; `.go-version` and `.node-version`, each with the
  version that the step chooses (at least the minimum of `16a`) and
  records there; the `clippy.toml` of each crate (`disallowed-types`,
  `disallowed-methods`); the tasks `lines` and `name`; the name in
  `crates/model/src/name.rs`; the job `lint` and the job `test` of
  `ci.yml`.
- **Checks:** CI is green. The tests of the tasks run each task on a
  temporary git repository that the test makes: a file of 351 lines makes
  `cargo xtask lines` fail; the word `ikarita` in a Rust string makes
  `cargo xtask name` fail, and the same word in `README.md`, in
  `.github/` or in the key `repository` of a `Cargo.toml` does not.

## 2. The model

- **Spec files:** `02a`–`02d`, the types of `03a`.
- **Needs:** 1.
- **Acceptance:** the types of the map data, its JSON writer and reader,
  the grammar of the stable names, the types of the reader boundary.
- **Checks:** unit tests: the example of `02e` is written byte for byte,
  read back and written again with the same bytes; each case of the
  grammar of `02d`; each rule of escape of `02c`.

## 3. The command runner

- **Spec files:** `03e`, `03a` (outside commands), the time limits of
  `10a`.
- **Needs:** 2.
- **Acceptance:** `ikarita-exec` with the `CommandRunner` for `cargo` and
  `go`, and the general runner with a time limit.
- **Checks:** unit tests with fake programs on the `PATH`: the
  environment of `03e`, an argument that is not permitted (the
  `internal` error), a missing command (`MissingCommand { command }`),
  the time limit (`CommandFailed`), the removal of the root folder from
  the standard error that the runner returns.

## 4. The core: from the facts to the map data

- **Spec files:** `07a`, `02b` (the files of a part), `03b` (how the
  test compares). The join (`07e`) waits for step 8.
- **Needs:** 2.
- **Acceptance:** the run of the readers, the check of the facts, the
  merge of the relations, the descriptions, the files and their hashes,
  `notLookedFor`, the sort; the test harness of `tests/examples.rs` for
  `expected/map.json` and `expected/error.txt`.
- **Checks:** unit tests with facts made in the test: each rule of the
  merge, the owner of a file, the hash of a span, each internal error of
  the check of the facts, `NothingToMap`; the harness does not compare an
  expected file that does not exist.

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
- **Expected files:** `expected/map.json` or `expected/error.txt` of
  each example of this step.

## 6. The Rust reader: relations

- **Spec files:** `04c`.
- **Needs:** 5.
- **Checks:** the example `rust-uses`. The step writes the files of
  `example-shop` and `example-shop-before`; a test of this step checks
  the relations between the crates of `example-shop` from the facts of
  the Rust reader, with no expected file. Their `expected/map.json` waits
  for step 9.
- **Expected files:** `expected/map.json` of `rust-uses`.

## 7. The Go reader

- **Spec files:** `05a`, `05b`.
- **Needs:** 4.
- **Checks:** the examples `go-root-module`, `go-nested-modules`,
  `go-test-only-package`, `go-descriptions`, `go-broken-manifest`,
  `go-build-constraints`, `go-skipped-folders`, `go-imports`,
  `go-syntax-error`, `go-two-package-names`, `go-module-no-packages`,
  `go-tags`; the test with no `go`.
- **Expected files:** `expected/map.json` or `expected/error.txt` of
  each example of this step.

## 8. The Wrangler reader and the join

- **Spec files:** `06a`, `06b`, `07e` (the join by a shared name).
- **Needs:** 6, 7.
- **Checks:** each example `wrangler-*`; `mixed-root-folder`,
  `mixed-binding-join`.
- **Expected files:** `expected/map.json` or `expected/error.txt` of
  each example of this step.

## 9. The patterns

- **Spec files:** `03c`, `04d`, `05c`.
- **Needs:** 8.
- **Checks:** each example `rust-pattern-*` and `go-pattern-*`; the
  complete `map.json` of `example-shop`, `example-shop-before`,
  `example-fleet` and `example-fleet-before`; the time of `example-fleet`
  (`16b`). The step writes the files of `example-fleet` and
  `example-fleet-before`.
- **Expected files:** `expected/map.json` of each example of this step,
  and of `example-shop`, `example-shop-before`, `example-fleet` and
  `example-fleet-before`.

## 10. Levels, change and impact

- **Spec files:** `07b`, `07c`, `07d`, `07f`.
- **Needs:** 9.
- **Acceptance:** also the reference walk of `07d` in the core crate,
  used only by the tests.
- **Checks:** `expected/change.json` of `example-shop` against
  `example-shop-before`, and of `example-fleet` against
  `example-fleet-before`; each case of the tests of `07f`; the impact
  table of `07d` and its other cases; the neighbours and the home of
  `07b` on `example-shop`.
- **Expected files:** `expected/change.json` of each pair;
  `expected/impact.json` of each example.

## 11. The places

- **Spec files:** `08a`, `08b`.
- **Needs:** 10.
- **Checks:** `expected/places.json` of `example-shop` and
  `example-fleet` (each with the compared map of its `-before` example),
  and of each example `places-*`; the six checks of the tests of `08b`.
- **Expected files:** `expected/places.json` of each example.

## 12. The pages of the committed map

- **Spec files:** `09a`–`09e`.
- **Needs:** 11.
- **Acceptance:** the bytes of each map file, made in memory by
  `ikarita-core`.
- **Checks:** `expected/docs/ikarita/` of each example; the four pages of
  `09d` and `09e` byte for byte; the examples `committed-map-names`,
  `committed-map-descriptions`, `committed-map-limit`; the byte rules and
  the links of `09e`.
- **Expected files:** `expected/docs/ikarita/` of each example.

## 13. git, map and check

- **Spec files:** `10a`, `10b`, `10d` (map and check), `09a` (the safety
  rule and the writing), `03a` (the list of files of a working folder).
- **Needs:** 12.
- **Acceptance:** `ikarita-git` for the calls that `map` and `check`
  need; the arguments, the help, the streams, the exit codes and the JSON
  of `map` and `check`. The setup of `map` waits for step 14.
- **Checks:** the tests of the commands of `10e` for `map` and `check`;
  the examples `committed-map-safety` and `committed-map-safety-path`,
  with the test procedure of `09e`; the job `git-2.31`. After this step
  ikarita can map a repository and CI can check it (D105).
- **Expected files:** `expected/messages.txt` and `expected/docs/ikarita/`
  of `committed-map-safety` and `committed-map-safety-path`.
- **ikarita maps its own repository** from this step on: the step commits
  `docs/ikarita/` of the repository of ikarita, and the CI of the
  repository runs `ikarita check` with the tool built from the same
  commit. Step 14 adds the hook and the CI job file (D151).

## 14. Freshness

- **Spec files:** `11a`, `11b`, `11c`, `11d`, `10c` (`hook`), `13a`
  ("The export").
- **Needs:** 13.
- **Acceptance:** the hook scripts, their installation, the repair in
  each clone, the warning at each run for `core.hooksPath` (D121), the
  merge setting, the CI job file, the versions (the rows `tool-older`,
  `version-unreadable` and `map-older` are in step 13; this step adds the note `version-raised`,
  which changes the CI job file), `ikarita hook <event>`,
  `ikarita hook <event> --json` (the result `hook { event, files,
  replaced, warnings }` of `10d`), the replacement of a commit (D120),
  the repair of a conflict (D122);
  the export of a tree, as a function of `ikarita-git`, which step 16
  uses again. The command `hook` in the help, and the texts of the setup
  in the help of `map` and in `map --dry-run` (`10a`, `10b`). Each later
  step that adds a command adds its lines to the help in the same way.
- **Checks:** the tests of `11c` and the tests of `hook` in `10e`: each
  git event, each merge case, each
  git fact, the installation, the setup lines, the CI job file for a Rust,
  a Go and a mixed repository, the versions; the tests of the export of
  `13a`.

## 15. The skill

- **Spec files:** `15`, `10c` (`skill`).
- **Needs:** 13.
- **Checks:** "The tests of the skill" of `10e`.

## 16. The compared point and the age of a description

- **Spec files:** `13a`, `13b`.
- **Needs:** 14.
- **Checks:** tests with real git repositories: the looks (through the
  library function that `open` calls to record a look), the default
  rule after a commit, a merge and a rebase, `--since`, the export of a
  tree with a filter and with Git LFS, the cache, an old tree that cannot
  be read; the age of each description, a description that is not
  committed, the time limit of a git call.

## 17. The interactive page and open

- **Spec files:** `12a`–`12g`, `10c` (`open`), `14a` (the snapshot of a
  local page), `16a` (the view).
- **Needs:** 10, 11, 14, 15, 16.
- **Acceptance:** `ikarita-view` and `ikarita open` with `--out` and
  `--since`.
- **Checks:** the job `browser` in Chromium, Firefox and WebKit with the
  automatic check of `12g` on `example-shop` and on `example-fleet` with
  `example-fleet-before` as the compared point; the marks of the impact
  view against `expected/impact.json`; the size and the speed of the
  page (`12g`, `16b`); the tests of the commands of `10e` for `open`; the
  privacy tests 1, 2 and 4 of `14a`.

## 18. The lock

- **Spec files:** `14d`, `14a` (the encoding).
- **Needs:** 17.
- **Checks:** the test vector in Rust (`ikarita-share` with `lock`), and
  in the browser through the test page of the lock of the view crate;
  the other tests of `14d`.

## 22. The parse in a child process

- **Spec files:** `03e` (the parse child), `04b` (the parse child, the
  memory of the reader, the stack), `04c` (the budget of paths), `05a`
  (the parse child), `03a` (the boundary).
- **Needs:** 5, 6, 7, 9 (the readers and their patterns). It comes
  before step 19.
- **Checks:** the tests of the parse child in `ikarita-exec` (a child
  that serves many requests, ends after its work, stops one or two
  times, passes its time limit, does not read a large request, has
  another version); the requests and replies of each reader through a
  channel and in its process; the budget of paths; the tests of the
  commands with a child that stops on a Rust file and on a Go file, and
  on Linux at the memory limit; the measures of the memory and the time
  of `map` before and after, on this repository and on hostile files
  (the ticket of the step records them).

## 19. The share service

- **Spec files:** `14b`, `14e`, `14f`, `16a` (the service,
  `cargo xtask view`).
- **Needs:** 18, 22.
- **Checks:** the job `service` with the tests of `14b` and `14f`; the
  tests of `14e` in the job `browser`; the job `view`.

## 20. share and unshare

- **Spec files:** `14c`, `10c` (`share`, `unshare`), `14a` (the address
  of the service, test 3 and 5).
- **Needs:** 19.
- **Checks:** the tests of `14c` against `wrangler dev`.

## 21. The release

- **Spec files:** `16b` (the release), `16a` (the README).
- **Needs:** each step before.
- **Acceptance:** `release.yml`, with the input `service`; the sections
  of `README.md`.
- **Checks:** `release.yml` runs to the end on a tag of a test version in
  a fork, with a service of its own (the input `service`) and with
  `cargo publish --workspace --dry-run` in place of step 8; the four
  binaries run their smoke test. `cargo publish --workspace` needs a
  recent cargo: the builder verifies the minimum version of cargo for it
  and uses that version or a newer one in this check.

# After v0

The steps of the releases after v0 continue the numbers. They have the same
rules.

## 23. The TypeScript and JavaScript reader

- **Release:** `0.1.0-alpha.5` (D213).
- **Spec files:** `19a`–`19e`, `06a` (the served website), `16d`.
- **Needs:** 22, and the five roles in the model, the core and the page
  (D204), with the needs of `19d`.
- **Acceptance:** the crate `ikarita-reader-js`; the JSON parser of the
  Wrangler reader in a crate that both readers use; the fact
  `served-folder` in the Wrangler reader and its join in the core, which
  also gives `served-folder-above` (D225).
- **Checks:** each example `js-*`, `mixed-tools-only`,
  `mixed-worker-website`, `mixed-worker-website-cases` and
  `mixed-same-folder`; the checks with no example of `19e`; a level with 150
  files (ticket 23); the parts of
  each older example are the same as before.
- **Expected files:** each expected file of the examples of this step;
  `wrangler-not-read` changes (`assets`).

## 24. The folder map

- **Release:** `0.1.0-alpha.6` (D213, D259).
- **Spec files:** `20a`, `20b`, and the sections of `07b`, `07c`, `07d`,
  `08a`, `08b`, `12a` to `12f`, `14a` and `02d` that name them.
- **Needs:** 23.
- **Acceptance:** the folder boxes and their pictures in the core; the
  snapshot 4; the path row, the head and the line `contains` on each
  picture; the folder box, its card and its row in the tree; the marks and
  the positions of a folder ([ticket 24](/build/tickets/24-folder-map.md)).
- **Checks:** the tests of `20a` and `20b`; the property test of the lines
  over each example and 500 generated pictures; the committed map of each
  example and of ikarita does not change; the size of the script.
- **Expected files:** `places.json`, `change.json` and `impact.json` of
  each example change once (the folder pictures and the path row).

## 25. Services, databases and jobs

- **Release:** `0.1.0-alpha.7` (D213, D272 to D289).
- **Spec files:** `21a` to `21d`, and the sections of `02a` to `02d`,
  `03a`, `06a`, `08a`, `09a`, `12e`, `12g` and `14a` that name them.
- **Needs:** 24.
- **Acceptance:** the catalog; the package and variable facts of the
  three language readers; the catalog join; the jobs; the card with
  `Not known from the code`; the committed pages; format 3 and the
  snapshot 5 ([ticket 25](/build/tickets/25-services-and-jobs.md)).
- **Checks:** the tests of `21a` to `21c`; the size of the script (at
  most 180 000 bytes); the speed of 1 000 JavaScript files.
- **Expected files:** each `expected/map.json` changes once (format 3,
  the general entries); the examples with Wrangler crons or consumers get
  their jobs.

## 26. Addresses, website calls and the pages of frameworks

- **Release:** `0.1.0-alpha.8` (D213, D288, D300 to D319).
- **Spec files:** `22a` to `22d`, and the sections of `02b` to `02d`,
  `03a`, `03c`, `06a`, `09a`, `12e`, `12g`, `14a`, `21a` and `21c` that
  name them.
- **Needs:** 25.
- **Acceptance:** the hosts of the catalog; the address facts of the
  three language readers; the own hosts of the Wrangler routes; the
  address join and the web address parts; the pages and routes of
  Next.js, Astro and SvelteKit; the line from a website to its API; the
  card; format 4 and the snapshot 6
  ([ticket 26](/build/tickets/26-addresses-and-pages.md)).
- **Checks:** the tests of `22a` to `22c`; the size of the script (at
  most 180 000 bytes); the speed of 1 000 JavaScript files, and of the
  Rust and Go readers.
- **Expected files:** each `expected/map.json` changes once (format 4,
  the general entries); the Next.js examples get their pages.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D77 | The introduction; the checks of each step |
| D105 | The introduction; step 13 (`map` and `check` first); steps 19–20 (the share service last) |
| D120, D121, D122 | Step 14 |
| D151 | Step 13 (ikarita maps its own repository) |
| D84 | Step 19 (the job `view`) |
| D152 | The introduction; The steps |
| D163 | The steps (step 22, before step 19) |
| D213 | After v0 (step 23) |

# Related

- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
- [The overview](/spec/01a-overview.md)
- [The words](/spec/01b-words.md)
- [Example repositories](/spec/03b-example-repositories.md)
- [The smaller examples](/spec/03d-small-examples.md)
- [The example repository example-shop](/spec/03f-example-shop.md)
- [The committed map: examples](/spec/09d-committed-map-examples.md)
- [The repository of ikarita: the libraries](/spec/16d-libraries.md)
- [After v0](/spec/17-after-v0.md)
- [The TypeScript and JavaScript reader](/spec/19a-js-reader.md)
