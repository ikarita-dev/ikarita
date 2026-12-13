---
type: Spec
title: "ikarita v0 spec — the command runner"
description: "Specifies the outside commands that a reader can use, and how the core runs the outside commands of a reader: the search on the PATH, the folder and the input, the time limit and the process group, the environment variables, and the permitted arguments."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-13T23:14:31+09:00" }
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

- It starts only `cargo metadata` and `go list` (with or without `-m`),
  with the permitted arguments below.
- It finds `cargo` or `go` on the `PATH`. It skips each empty and each
  relative entry of the `PATH`, because such an entry names the current
  folder, which can be a folder of the repository. When the command is
  not found, it gives `MissingCommand { command }`. The reader adds
  `neededFor` ([The reader boundary](/spec/03a-reader-boundary.md)). The
  command gets a `PATH` with only the absolute entries of the `PATH` of
  the person, in their order.
- The root of the tree must be an absolute path of a folder. A call
  names a folder of the tree. The folder, after its symbolic links are
  resolved, must be inside the resolved root; else the runner does not
  start the command and gives
  `Internal { message: "the folder <folder> is not in the tree" }`.
- It runs `go` in that folder. It runs `cargo` in the root folder of the
  system (`/`), never in the repository, with the absolute path of the
  manifest: the `--manifest-path` of the call made absolute from the
  folder of the call, or `<folder>/Cargo.toml` when the call has none.
  `rustup` reads a toolchain file (`rust-toolchain.toml`,
  `rust-toolchain`) from the folder of the run and the folders above it,
  not from the manifest (measured with rustup 1.29.3), and a toolchain
  file with an absolute `path` runs a program of that folder. So no
  toolchain file and no `.cargo/config.toml` of the repository has an
  effect. `/` is owned by the system, where a temporary folder can be
  written by each person of the computer.
- Each run has an empty standard input.
- Each run is in a process group of its own. When the command stops, and
  at the time limit, the runner kills the whole group, so that no program
  that the command started stays and keeps its output open.
- The runner records the group of each run while it runs. On `SIGINT`,
  `SIGTERM` and `SIGHUP`, the tool kills each recorded group before it
  exits, and starts no new run, so that no child runs on
  ([The commands](/spec/10a-commands.md), "No partial map").
- It stops a run that takes more than 60 seconds, and gives
  `CommandFailed` with the message `"<command>" did not stop in 60
  seconds`. The limit is for each run. `command` is the name of the call:
  `cargo metadata`, `go list -m` (the arguments hold `-m`) or `go list`.
  `folder` is the folder of the run, relative to the root (`.` for the
  root).
- When the system cannot start the command, or cannot wait for it or read
  its output (for example, the folder does not exist), it gives
  `CommandFailed` with the message `"<command>" could not run: <the
  message of the system>`.
- It sets the environment variables of the next section for each run,
  over the values of the person.
- It removes the absolute root of the tree from the standard error that it
  returns and from its own messages: each occurrence of the root followed
  by `/`, and of the same root after its symbolic links are resolved (on
  macOS, `/private/var/…` for `/var/…`). The readers do not do it again.

A reader sets no environment variable itself. `cargo` and `go` are tools
of the language, not readers (D75).

## The permitted arguments

A call that breaks one of these rules is a defect of the tool: the runner
does not start the command, and gives
`Internal { message: "forbidden argument <argument> for <command>" }`
(for a missing argument: `missing argument <argument> for <command>`).
The tool stops with the error `internal`.

- `cargo metadata` gets only `--format-version 1`, `--no-deps`,
  `--offline`, and one `--manifest-path <path>` (also in the form
  `--name=value`). It must always get `--no-deps` and `--offline`,
  because a full resolve can need the network. Each other argument (for
  example `--config`, `-Z`, `--features` or a `+toolchain`) is refused.
  The path of `--manifest-path` must be a file of the tree, after its
  symbolic links are resolved.
- `go list` must not get `-export`, `-compiled` or `-toolexec`, because
  they build code or run a program. It gets `-mod` only with the value
  `readonly`, in each form (`-mod=readonly`, `--mod=readonly`,
  `-mod readonly`), because the other modes can change `go.mod` or read a
  `vendor` folder. Each other flag, for example `-e`, `-find` and
  `-json=…`, is permitted.

# Environment variables

The runner sets these variables, so that the command cannot use the
network, download a toolchain, run a program of the repository, or give a
result that depends on the computer (D59, D69):

| Command | Variables |
| --- | --- |
| both | `LC_ALL=C` |
| `cargo` | `CARGO_NET_OFFLINE=true`, `RUSTUP_AUTO_INSTALL=0`, `RUSTC_WRAPPER=` (empty), `RUSTC_WORKSPACE_WRAPPER=` (empty), `CARGO_TERM_COLOR=never` |
| `go` | `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOFLAGS=-mod=readonly`, `GOWORK=off`, `GOENV=off`, `GOOS=linux`, `GOARCH=amd64`, `CGO_ENABLED=1`, `GO111MODULE=on`, `GOAMD64=v1`, `GOEXPERIMENT=` (empty) |

- `GOOS=linux` and `GOARCH=amd64` make the set of built Go files the same
  on macOS and on Linux.
- `GO111MODULE=on`, `GOAMD64=v1` and an empty `GOEXPERIMENT` stop a
  value of the person from changing the mode or the set of files.
- `CGO_ENABLED=1` puts the Go files that import `"C"` in `CgoFiles`, so a
  Go package with only such files is on the map. `go list` runs no C
  compiler for it (measured).

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D59 | The outside commands; The rules of the runner; The permitted arguments; Environment variables |
| D69 | Environment variables |
| D75 | The outside commands; The rules of the runner |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, cargo, crates and tags](/spec/04a-rust-reader.md)
- [The Go reader](/spec/05a-go-reader.md)
