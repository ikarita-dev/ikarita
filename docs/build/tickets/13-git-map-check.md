---
type: Ticket
title: "git, map and check"
description: "Builds ikarita-git and the commands map and check, so that ikarita maps its own repository."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["12"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T20:00:42+09:00" }
---

## Question

Build `ikarita-git` and the commands `map` and `check`, with their
arguments, help, streams, exit codes and JSON. After this step ikarita
maps its own repository, and its CI checks that map (D151).

This is step 13 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The commands: the common rules](/spec/10a-commands.md) (`10a`)
- [The commands: map and check](/spec/10b-commands-map-check.md) (`10b`)
- [The commands: JSON and messages](/spec/10d-commands-output.md) (`10d`)
- [The committed map: folder, file names and header](/spec/09a-committed-map.md) (`09a`)
- [The reader boundary](/spec/03a-reader-boundary.md) (`03a`)

## Blocked by

- [The pages of the committed map](/build/tickets/12-committed-map-pages.md)

## Acceptance

- `ikarita-git` for the calls that `map` and `check` need; the arguments,
  the help, the streams, the exit codes and the JSON of `map` and `check`.
  The setup of `map` waits for step 14.
- **ikarita maps its own repository** from this step on: the step commits
  `docs/ikarita/` of the repository of ikarita, and the CI of the
  repository runs `ikarita check` with the tool built from the same
  commit. Step 14 adds the hook and the CI job file (D151).

## Checks

- the tests of the commands of [`10e`](/spec/10e-commands-tests.md) for
  `map` and `check`; the examples `committed-map-safety` and
  `committed-map-safety-path`, with the test procedure of
  [`09e`](/spec/09e-committed-map-tests.md); the job `git-2.31`. After
  this step ikarita can map a repository and CI can check it (D105).
- the time of `example-fleet` ([`16b`](/spec/16b-tests-release.md), line
  90): from this step, the test times `ikarita map --dry-run` on
  `example-fleet` (less than 5 seconds, the time of `cargo metadata`
  included). Until this step, `tests/examples/fleet.rs` times the readers
  and the core.

## Expected files

- `expected/docs/ikarita/` and `expected/messages.txt` of the two safety
  examples `committed-map-safety` and `committed-map-safety-path`, with
  the test procedure of [`09e`](/spec/09e-committed-map-tests.md).

## Answer

Resolved 2026-12-13, on the branch `feat/step-13-map-check`, merged into
`feat/m1-map-and-check` after the review of the lead and of two review
workers.

- `ikarita-git`, the common rules of the commands, `ikarita map` (with
  `--dry-run` and `--json`) and `ikarita check` (the four groups). The
  writes use temporary files and renames under one lock, so a signal
  never leaves a partial map or a temporary file; a symbolic link never
  lets `map` touch a file outside `docs/ikarita/`; a child process stops
  with the tool. The git calls keep the environment of a hook (`11a`).
- The two safety examples, and the CI jobs `git-2.31` and `map`.
- The first real use, on this repository, found that a module named
  `index` gave a page `index.md`, which OKF reserves: `index` and `log`
  are now reserved names (`09a`).
- The map of this repository is committed in `docs/ikarita/` (D151):
  165 files, 163 parts, written in 0.3 seconds.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
