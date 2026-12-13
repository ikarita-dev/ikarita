---
type: Ticket
title: "The workspace"
description: "Sets up the Cargo workspace of ikarita with its empty crates, its toolchain files, its code rules and its first CI jobs."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: []
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:23:16+09:00" }
---

## Question

Build the workspace of ikarita: each crate of
[`16a`](/spec/16a-repository.md) as an empty library, the toolchain and
version files, the rules of the code as tasks of `cargo xtask`, the name
in one place, and the jobs `lint` and `test` of CI.

This is step 1 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The repository of ikarita: layout and rules of the code](/spec/16a-repository.md) (`16a`)
- [The repository of ikarita: the tests, the CI and the release](/spec/16b-tests-release.md) (`16b`)

## Blocked by

Nothing. This is the first step.

## Acceptance

- the workspace with each crate of [`16a`](/spec/16a-repository.md) as an
  empty library; `rust-toolchain.toml` (`channel = "stable"`); `deny.toml`
  with the licences of [the libraries](/spec/16d-libraries.md);
  `.cargo/config.toml`; `.go-version` and `.node-version`, each with the
  version that the step chooses (at least the minimum of
  [`16a`](/spec/16a-repository.md)) and records there; the `clippy.toml`
  of each crate (`disallowed-types`, `disallowed-methods`); the tasks
  `lines` and `name`; the name in `crates/model/src/name.rs`; the job
  `lint` and the job `test` of `ci.yml`.

## Checks

- CI is green. The tests of the tasks run each task on a temporary git
  repository that the test makes: a file of 351 lines makes `cargo xtask
  lines` fail; the word `ikarita` in a Rust string makes `cargo xtask
  name` fail, and the same word in `README.md`, in `.github/` or in the
  key `repository` of a `Cargo.toml` does not.

## Expected files

None named in `16c`.

## Answer

Resolved 2026-12-13, on the branch `feat/step-01-workspace`, merged into
`feat/m1-map-and-check` after the review of the lead and of two review
workers.

- The Cargo workspace with each crate of `16a`, the toolchain files, the
  clippy rules of each crate, `deny.toml`, and the CI jobs `lint` and
  `test`. `cargo xtask ci` runs the same steps as CI.
- The tasks `lines`, `name` and `ci` of `xtask`, with 43 tests. Each git
  call of `xtask` removes the variables `GIT_*`, so a test or a task never
  changes a different repository.
- Spec corrections in `16a`, `16b` and `16d`: `cargo deny --workspace
  check` and `cargo clippy --workspace`; `xtask` depends on `model` and is
  a developer tool; the name rule does not scan the Wrangler file and the
  pages of the share service; the minimum Rust version is for the
  published crates only; the advisories that fail.
- Not verified yet: the CI on GitHub. It runs after the merge of M1.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
