---
type: Ticket
title: "The command runner"
description: "Builds the crate ikarita-exec, which starts cargo, go and other programs with a fixed environment and a time limit."
x-wayfinder-type: task
x-wayfinder-status: open
x-wayfinder-blocked-by: ["02"]
x-ikarita-milestone: "M1"
tags: [ikarita, build, m1]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T11:04:15+09:00" }
---

## Question

Build `ikarita-exec`: the `CommandRunner` for `cargo` and `go`, and the
general runner with a time limit. It is the only crate that starts a
program.

This is step 3 of [the build order](/spec/16c-build-order.md), in
milestone M1 of [the build map](/build/map.md).

## Spec files

- [The command runner](/spec/03e-command-runner.md) (`03e`)
- [The reader boundary](/spec/03a-reader-boundary.md) (`03a`)
- [The commands: the common rules](/spec/10a-commands.md) (`10a`)

## Blocked by

- [The model](/build/tickets/02-model.md)

## Acceptance

- `ikarita-exec` with the `CommandRunner` for `cargo` and `go`, and the
  general runner with a time limit.

## Checks

- unit tests with fake programs on the `PATH`: the environment of
  [`03e`](/spec/03e-command-runner.md), an argument that is not permitted
  (the `internal` error), a missing command (`MissingCommand { command
  }`), the time limit (`CommandFailed`), the removal of the root folder
  from the standard error that the runner returns.

## Expected files

None named in `16c`.

## Answer

Not resolved yet.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
