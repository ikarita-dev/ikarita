---
type: Spec
title: "ikarita v0 spec — the command runner"
description: "Specifies the outside commands that a reader can use, and how the core runs the outside commands of a reader: the search on the PATH, the folder and the input, the time limit, the environment variables, and the arguments that are not permitted."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T09:07:08+09:00" }
---

This file specifies the outside commands that a reader can use, and the
`CommandRunner` of the core that runs them. The `CommandRunner` interface
and the errors are in
[The reader boundary](/spec/03a-reader-boundary.md). The exact arguments
of each command are in the reader files:
[The Rust reader](/spec/04a-rust-reader.md) for `cargo metadata` and
[The Go reader](/spec/05a-go-reader.md) for `go list`.

# The outside commands

A reader can run only these commands, through the `CommandRunner` of the
core (D59, D75). The reader files give the exact arguments.

| Command | Reader | Purpose |
| --- | --- | --- |
| `cargo metadata --format-version 1 --no-deps --offline` | `rust` | The crates, their targets and their dependencies |
| `go list` | `go` | The packages, their files and their imports |
| `go list -m` | `go` | The Go module |

The runner of this file runs them. `cargo` and `go` are tools of the
language, not readers. The reader is the code inside the tool that calls
them and turns their output into facts (D75).

# The rules of the runner

A reader runs `cargo` and `go` only through the runner. The runner
enforces these rules (D59):

- It starts only `cargo` or `go`, found on the `PATH`. When the command is
  not found, it gives `MissingCommand { command }`. The reader adds
  `neededFor` ([The reader boundary](/spec/03a-reader-boundary.md)).
- It runs the command in a folder of the tree, with an empty standard
  input.
- It stops a run that takes more than 60 seconds, and gives
  `CommandFailed` with the message `"<command>" did not stop in 60
  seconds`. The limit is for each run. `command` is the name of the call:
  `cargo metadata`, `go list -m` (the arguments hold `-m`) or `go list`.
  `folder` is the folder of the run, relative to the root (`.` for the
  root).
- It sets the environment variables of the next section for each run,
  over the values of the person.
- `go list` must not get `-export`, `-compiled` or `-toolexec`, because
  they build code or run a program. `cargo metadata` must always get
  `--no-deps` and `--offline`, because a full resolve can need the
  network. A call that breaks this rule is a defect of the tool: the
  runner does not start the command, and gives
  `Internal { message: "forbidden argument <argument> for <command>" }`
  (for a missing argument: `missing argument <argument> for <command>`).
  The tool stops with the error `internal`.
- It removes the absolute root of the tree from the standard error that it
  returns and from its own messages: each occurrence of the root followed
  by `/`, and of the same root after its symbolic links are resolved (on
  macOS, `/private/var/…` for `/var/…`). The readers do not do it again.

A reader sets no environment variable itself. `cargo` and `go` are tools
of the language, not readers (D75).

# Environment variables

The runner sets these variables, so that the command cannot use the
network, download a toolchain, run a program of the repository, or give a
result that depends on the computer (D59, D69):

| Command | Variables |
| --- | --- |
| both | `LC_ALL=C` |
| `cargo` | `CARGO_NET_OFFLINE=true`, `RUSTUP_AUTO_INSTALL=0`, `RUSTC_WRAPPER=` (empty), `RUSTC_WORKSPACE_WRAPPER=` (empty), `CARGO_TERM_COLOR=never` |
| `go` | `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOFLAGS=-mod=readonly`, `GOWORK=off`, `GOENV=off`, `GOOS=linux`, `GOARCH=amd64`, `CGO_ENABLED=1` |

- `GOOS=linux` and `GOARCH=amd64` make the set of built Go files the same
  on macOS and on Linux.
- `CGO_ENABLED=1` puts the Go files that import `"C"` in `CgoFiles`, so a
  Go package with only such files is on the map. `go list` runs no C
  compiler for it (measured).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D59 | The outside commands; The rules of the runner; Environment variables |
| D69 | Environment variables |
| D75 | The outside commands; The rules of the runner |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, cargo, crates and tags](/spec/04a-rust-reader.md)
- [The Go reader](/spec/05a-go-reader.md)
