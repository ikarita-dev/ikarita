---
type: Spec
title: "ikarita v0 spec — the command runner"
description: "Specifies the outside commands that a reader can use, and how the core runs the outside commands of a reader: the search on the PATH, the folder and the input, the time limit and the process group, the environment variables, and the permitted arguments; and the parse child, in which the Rust and Go readers parse their files."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-20T00:34:15+09:00" }
---

This file specifies the outside commands that a reader can use, and the
`CommandRunner` of the core that runs them. The `CommandRunner` interface
and the errors are in
[The reader boundary](/spec/03a-reader-boundary.md). The exact arguments
of each command are in the reader files:
[The Rust reader](/spec/04a-rust-reader.md) for `cargo metadata` and
[The Go reader](/spec/05a-go-reader.md) for `go list`. The runner also
starts the **parse child**, in which the Rust and Go readers parse their
files (D156, D163): see "The parse child" below.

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
  `cargo` takes only UTF-8 arguments. When that absolute path is not
  UTF-8 (only the root can make it so: each file of the tree is UTF-8;
  Linux allows such a root), the runner does not start `cargo` and gives
  `CommandFailed` with the message `the path of the repository is not
  valid UTF-8, and cargo takes only UTF-8 paths`. The tool gives this
  message the code `root-not-utf8`
  ([The commands: output and messages](/spec/10d-commands-output.md)).
  `go` runs in the folder with relative arguments, so it reads such a
  repository.
  `rustup` reads a toolchain file (`rust-toolchain.toml`,
  `rust-toolchain`) from the folder of the run and the folders above it,
  not from the manifest (measured with rustup 1.29.3), and a toolchain
  file with an absolute `path` runs a program of that folder. So `rustup`
  reads no toolchain file and `cargo` no `.cargo/config.toml` of the
  repository. Only the system can write a `.cargo` folder or a toolchain
  file in `/`. A personal `rustup override` of the folder of the
  repository has no effect either.
- The runner reads the channel of the toolchain file of the repository
  itself, so that a manifest that needs it (for example `cargo-features`
  of `nightly`) still reads: the nearest file from the folder of the
  manifest up to the root of the tree, in each folder `rust-toolchain`
  (one line, or TOML) before `rust-toolchain.toml` (key
  `toolchain.channel`), as `rustup` searches. Only a file of the file
  list of the tree counts (03a: a regular file, no symbolic link). The
  runner checks it again: it opens the file without following a link and
  without blocking, reads it only when it is a regular file of at most
  64 KiB (else: no channel), and ends the search at a folder that is
  outside the root after its links are resolved. When the nearest file has
  a channel name and no `path` key, the run gets
  `RUSTUP_TOOLCHAIN=<channel>`, with `RUSTUP_AUTO_INSTALL=0`. A channel
  name is `stable`, `beta`, `nightly` or a version `1.2` or `1.2.3`, then
  an optional date `-YYYY-MM-DD`, then an optional target of lowercase
  letters, digits, `_` and `-`; at most 100 bytes, no `/`, no `\`. Each
  other value, and each `path`, is ignored: the runner never gives a path
  to `rustup`. When `rustup` says that the channel is not installed
  (`error: toolchain '…' is not installed`), the runner gives
  `CommandFailed` with the message `needs the Rust toolchain <channel>,
  which is not installed`. The tool gives this message the code
  `toolchain-missing`, with its own repair
  ([The commands: output and messages](/spec/10d-commands-output.md)).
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
  macOS, `/private/var/…` for `/var/…`). It also removes both roots
  without their first `/`, followed by `/`, at the start of a path (at
  the start of the text, or after a space, a line end, a quote, a
  backquote, `(`, `[`, `<` or `=`): `cargo` runs in `/` and prints the
  path of a manifest from there (` --> tmp/x/Cargo.toml:1:9`). So each
  path is the path from the root of the repository (`Cargo.toml`,
  `sub/Cargo.toml`), the same on each computer. The readers do not do it
  again.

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

# The parse child

The Rust and Go readers parse their files in a child process, the
**parse child**, so that the system takes back all the memory of a parse
when the child ends (D156), and so that a crash of a parser stops only
the child (D163). The child is the tool itself; the only code that starts
it is the runner of this file (crate `ikarita-exec`).

## Who starts it

- The binary turns the parse child on at its start, with the path of its
  own executable that the system gives (`std::env::current_exe`). When
  the system gives no path, the binary does not turn it on. A program
  that calls the library, and the tests of a crate, do not turn it on.
  With no parse child, each reader serves its own requests in its own
  process, with the same code and the same requests and replies; the
  result is the same, only the memory is not given back.
- Each run of a reader gets its own channel to a child from the runner
  (`parseChannel(reader)` of 03a). The runner starts a child at the first
  request of the channel, not before: a reader that parses nothing starts
  no child. The Rust reader and the Go reader run at the same time, each
  with its own child.

## How it starts

- The program is the executable of the tool, with the two arguments
  `__parse-child <reader>` (`rust` or `go`). This argument is not a
  command for a person and is not in the help. With another reader, or a
  reader that parses no file, the tool exits with the code 2 at once.
- The folder of the child is the root of the tree; each path of a
  request is relative to it.
- The environment of the child is empty, except the variable of the tests
  (below) when the tool has it.
- The standard input and the standard output are pipes; the standard
  error goes to `/dev/null`, so no message of a crash reaches the person.
- The child runs in a process group of its own. The runner records the
  group while the child runs, as for each run: on `SIGINT`, `SIGTERM` and
  `SIGHUP` the tool kills it before it exits ("The rules of the runner").
  The child itself installs no handler of a signal.
- **The first line.** The child first writes one line:
  `<name>-parse-child <protocol> <version>`, where `<name>` is the name of
  the tool, the protocol is `1`, and the version is the version of the
  tool, for example `ikarita-parse-child 1 0.1.0-alpha.2`. The runner
  waits for it at most 60 seconds. When the line does not come, or is not
  exactly the line of this version of the tool (another version of the
  executable is now at the path), the request fails: the reader stops
  with `Internal` and the message `the parse child did not start: <the
  reason>`. The tool stops with the error `internal`.

## The messages

- A **request** is one line: JSON in UTF-8 with no line break inside, and
  a line feed at its end. Each reader defines its requests: one Rust file
  ([The Rust reader: modules](/spec/04b-rust-modules.md), "The parse
  child"), one Go package ([The Go reader](/spec/05a-go-reader.md),
  "The parse child"), or up to 64 Ruby files of at most 250 000 bytes
  together ([The Ruby reader](/spec/27a-ruby-reader.md), "The limits";
  D490).
- A **reply** is one line: one first byte, then JSON, then a line feed.
  The first byte is `+` when the child waits for the next request, and
  `.` when the child ends after this reply (its work is done, below). The
  JSON is `{"Ok": <the reply of the reader>}`, or `{"Err": "<message>"}`
  for a request that the child cannot serve (a defect of the tool): the
  reader then stops with `Internal` and that message. A line that the
  reader cannot read as its reply is a defect too: `Internal` with the
  message `the parse child of the <Rust|Go> reader gave a reply that is
  not valid: <the error>`.
- The JSON form of a request and of a reply is internal to one version of
  the tool: the first line makes sure that both sides are of the same
  version. The JSON of a reply can be as deep as the nesting of the
  modules of a file: the reader reads it with no limit of depth of the
  library, on its large stack; the guard of the file bounds the depth.
- The child serves one request at a time, in the order of the requests.

## The work of a child

The child counts the tokens of each file that it parses, as the limit of
tokens of its reader counts them (04b: the tokens that the guard read;
05a: the count before the parse). After the reply in which its count
reaches **1 000 000** tokens, the child ends (`.`), and the runner starts
a new child for the next request. So the system takes back the memory of
the child, also the freed blocks that the allocator of macOS keeps
(D156). A normal crate of a few hundred files needs one or a few
children; a hostile file of about 2 000 000 tokens has a child for
itself.

## The limits of a child

- **Time.** A request has **60 seconds for each file in it**, at least 60
  seconds (one Rust file; a Go package or a request of Ruby files with
  `n` files has `n` times 60 seconds). The time counts from the write of the request to the end of
  the reply. At the limit the runner kills the group of the child.
- **Memory on Linux.** At its start the child limits its own address
  space (`setrlimit` with `RLIMIT_AS`) to **4 GiB**, or to the hard limit
  of the system when that is lower. Over it, an allocation fails and the
  child stops. The 4 GiB hold the stack of 1 GiB of the thread of the
  Rust reader (virtual memory), the stack of 256 MiB of the Go reader, and
  about 1 GB for a file of 2 000 000 tokens, with a margin.
- **Memory on macOS.** No limit. macOS refuses a soft limit of
  `RLIMIT_AS` or `RLIMIT_DATA` under infinity with `EINVAL`, and does not
  enforce one: measured on 2026-12-15 on macOS 27.2 (Apple silicon), the
  call fails and an allocation of 2 GiB still works. On macOS the memory
  of a child is bounded only by the limits of each reader (8 MiB, 2 000
  000 tokens, the guard of depth, the budget of paths of 04c) and by the
  work of the child above, and the child gives all its memory back when
  it ends.
- These limits are far above what each file that the limits of its
  reader accept needs, so on a normal computer they never change the
  map. Only a file that needs more than 60 seconds can give another
  result on a slower computer.

## When a child stops

A child **stops** when it exits or is killed before its full reply: a
crash, a stack overflow, a panic, its memory limit, or the end of its
pipe. A line of another form than a reply is a stop too.

- After a stop that is not the time limit, the runner starts a new child
  and sends the same request one more time, so that a stop that comes
  from the earlier work of the child does not count against this file.
  A second stop, or a stop at the time limit, is the stop of the request.
- The reader then counts each file of the request as a **file that a
  limit refuses**, with the entry `files too large or too deeply nested
  to read` (03a), and the map goes on (D163): one hostile file never
  stops the run. The Go and Ruby readers first find the files that stop
  a child (05a, "The parse child"; 27a, "The limits"): a request of
  many files that stops is sent again one file at a time, so that a
  hostile file costs only itself (D490).
- When the system cannot start a child, write to it or read from it (an
  error of a pipe other than its end), the reader stops with `Internal`:
  `the parse child did not start: <the error>` or `the parse child could
  not run: <the error>`.
- At the end of the run of a reader, the runner kills the child that
  still runs and waits for it.

## The variable of the tests

The variable `<NAME>_TEST_PARSE_CHILD` (`IKARITA_TEST_PARSE_CHILD`) is
only for the tests. The runner gives it to the child when the tool has
it. Its value is `<act>:<text>`: for a request whose JSON holds the text,
the child does the act before it serves the request: `abort` (a crash),
`hang` (it never replies), or `memory` (it asks for 8 GiB, more than the
limit of Linux; on macOS nothing happens). A test makes the text match
only the request that it means, for example `abort:"path":"src/bad.rs"`
or `abort:["b/c.go",false]`.

# Decisions covered

| Decision | Where in this file |
| --- | --- |
| D59 | The outside commands; The rules of the runner; The permitted arguments; Environment variables |
| D69 | Environment variables |
| D75 | The outside commands; The rules of the runner |
| D156 | The parse child |
| D163 | The parse child (When a child stops) |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, cargo, crates and tags](/spec/04a-rust-reader.md)
- [The Go reader](/spec/05a-go-reader.md)
