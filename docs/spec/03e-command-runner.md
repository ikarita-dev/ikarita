---
type: Spec
title: "ikarita v0 spec — the command runner"
description: "Specifies the outside commands that a reader can use, and how the core runs the outside commands of a reader: the search on the PATH, the folder and the input, the time limit and the process group, the environment variables, and the permitted arguments; and the parse child, in which the Rust and Go readers parse their files."
tags: [ikarita, spec]
status: draft
generated: { by: "claude-code/claude-opus-5-6", at: "2026-12-28T08:11:03+09:00" }
---

This file specifies the outside commands that a reader can use, and the
`CommandRunner` of the core that runs them. The `CommandRunner` interface
and the errors are in
[The reader boundary](/spec/03a-reader-boundary.md). The exact arguments
of each command are in the reader files:
[The Go reader](/spec/05a-go-reader.md) for `go list`. The Rust reader runs
no command: it reads each `Cargo.toml` itself (D986). The runner also
starts the **parse child**, in which the Rust and Go readers parse their
files (D156, D163): see "The parse child" below.

# The outside commands

A reader can run only these commands, through the `CommandRunner` of the
core (D59, D75). The reader files give the exact arguments.

| Command | Reader | Purpose |
| --- | --- | --- |
| `go list` | `go` | The packages, their files and their imports |
| `go list -m` | `go` | The Go module |

The runner of this file runs them. `go` is a tool of the language, not a
reader. The reader is the code inside the tool that calls it and turns its
output into facts (D75).

# The rules of the runner

A reader runs `go` only through the runner. The runner
enforces these rules (D59):

- It starts only `go list` (with or without `-m`),
  with the permitted arguments below.
- It finds `go` on the `PATH`. It skips each empty and each
  relative entry of the `PATH`, because such an entry names the current
  folder, which can be a folder of the repository. It also skips each entry
  that is not there or is in the repository (D1082, the rule of
  [Freshness: the setup](/spec/11b-freshness-setup.md)): `npm run` adds one. When the command is
  not found, it gives `MissingCommand { command }`. The Go
  reader then reads the files ([The Go reader](/spec/05a-go-reader.md)). The
  command gets a `PATH` with only the other entries of the `PATH` of
  the person, in their order.
- The root of the tree must be an absolute path of a folder. A call
  names a folder of the tree. The folder, after its symbolic links are
  resolved, must be inside the resolved root; else the runner does not
  start the command and gives
  `Internal { message: "the folder <folder> is not in the tree" }`.
- It runs `go` in that folder.
- Each run has an empty standard input.
- Each run is in a process group of its own. When the command stops, and
  at the time limit, the runner kills the whole group, so that no program
  that the command started stays and keeps its output open.
- A program closes its output a moment before the system says that it
  ended. Then no output can wake the runner, so it looks again after 0.1
  milliseconds, and each next wait is two times longer, up to 20. A fixed
  wait of 20 milliseconds made some calls of git that much slower, by
  chance.
- The runner records the group of each run while it runs. On `SIGINT`,
  `SIGTERM` and `SIGHUP`, the tool kills each recorded group before it
  exits, and starts no new run, so that no child runs on
  ([The commands](/spec/10a-commands.md), "No partial map").
- It stops a run that takes more than 60 seconds, and gives
  `CommandFailed` with the message `"<command>" did not stop in 60
  seconds`. The limit is for each run. `command` is the name of the call:
  `go list -m` (the arguments hold `-m`) or `go list`.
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
  macOS, `/private/var/…` for `/var/…`). So each path is the path from
  the root of the repository (`go.mod`, `sub/go.mod`), the same on each
  computer. The readers do not do it again.

A reader sets no environment variable itself.

## The permitted arguments

A call that breaks one of these rules is a defect of the tool: the runner
does not start the command, and gives
`Internal { message: "forbidden argument <argument> for <command>" }`
(for a missing argument: `missing argument <argument> for <command>`).
The tool stops with the error `internal`.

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
| `go` | `LC_ALL=C`, `GOTOOLCHAIN=local`, `GOPROXY=off`, `GOFLAGS=-mod=readonly`, `GOWORK=off`, `GOENV=off`, `GOOS=linux`, `GOARCH=amd64`, `CGO_ENABLED=1`, `GO111MODULE=on`, `GOAMD64=v1`, `GOEXPERIMENT=` (empty) |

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
  no child. The readers run at the same time, each with its own first
  child, and more of them for a large work ("More than one child").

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
  the tool, the protocol is `2`, and the version is the version of the
  tool, for example `ikarita-parse-child 2 0.1.0-alpha.49`. The runner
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
  "The parse child"), or one file of each other language (D1100). The
  reply to a request depends only on the request and on the files that it
  names, never on another request.
- A **reply** is one line: one first byte, then the hash of the file when
  the reply can be kept ("The kept replies"), then JSON, then a line feed.
  The hash is `#`, the 64 hexadecimal digits of the SHA-256 of the bytes that
  the child read, and a space. The first byte is `+` when the child waits for the next request, and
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
- **The requests go ahead of the replies** (D1100). A reader that knows
  its files gives all its requests together, and takes each reply at its
  place in the list, in any order. The runner writes the next requests
  while the child works: at most 64 of them wait at a child, and at most
  64 000 bytes of their files (a larger file is alone). So the child never
  waits for the tool, also with many small files on a busy computer. The
  first request with no reply is the one that the child serves: when the
  child stops, only this request stops, and the ones after it go to the
  next child.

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

## More than one child

When a reader gives all its requests together, more children do the work
at the same time (D1101):

- One more child for each **256 000 bytes** of files, up to the cores that
  the system gives, and at most **8** children for one reader. All the
  readers together add at most 7 children to their first ones. A small
  repository has one child, as before.
- Each child takes the next requests of the list when it has place, so no
  child waits while there is work.
- A file of **128 000 bytes** or more goes only to the first child: the
  parse of a large file can take much memory, and so each reader has only
  one of them in memory at a time.
- **The worst case for the memory.** A repository made to use the most memory
  (many files just under 128 000 bytes that are only tokens) takes **2.2 GB**
  in all the children together for 2 seconds; with one child it takes 0.5 GB.
  A repository of 10 000 usual files takes the same memory as with one child
  (measured on 10 cores).
- An added child has a lower priority (`nice` 10): the program that the
  person uses during a commit comes first. The added children end with the
  last reply; the first one stays for the next request.
- When an added child cannot run (for example at the limit of processes of
  the person), the first child does its work. Only a failure of the first
  child stops the reader.
- The replies come in any order, and the reader puts each one at its place:
  the map is the same byte for byte with one child and with eight.

There is no option for it.

The run that prepares a map for the next `open` (13a, D1107) uses at most half of
these children, and all of it has the low priority.

## The kept replies

A run parses only the files that changed since an earlier run (D1104). The
tool keeps the reply of a child to a request for one file, and gives it again
when the request and the bytes of the file are the same:

- **Where.** `<common>/ikarita/replies/<program>/<reader>-<number>`, as the
  other kept files of
  [the compared point](/spec/13a-compared-point.md) ("The kept files"): only
  what the same user wrote counts, and no write follows a symbolic link. The
  worktrees of a clone share them, and a clone never gets them.
- **The program** is the start of the SHA-256 of the program file of the tool:
  another build can give another reply. When an update replaces the program
  during a run, the run keeps nothing. The replies of this program and of the
  one before it stay.
- **The request** has the path of the file, so a file that moved is parsed
  again. A map of a commit and the map of the working folder have the same
  requests, so one uses the replies of the other.
- **The bytes.** The tool reads each file and compares its SHA-256 with the
  hash that the child gave for the bytes that it parsed. So a file that
  changes during a run never gets the reply of its other content.
- **Never kept:** a request with no reply (a child that stopped), an error, a
  file over the limit of its reader, and a **Go package**, whose reply depends
  on more than one file. So a Go repository is not faster on a second run.
- **From 256 000 bytes** of files of one reader. The parse of less is faster
  than the look for the replies, and a small repository gets no file.
- **The files.** Each reader has 32 files, and a reply is in the one that the
  hash of its request gives: a commit that changes one code file writes one
  small file. A file is compressed (zlib). A failure to read or write one is
  ignored: the run parses.
- **The size.** The replies that the last run used, and older ones of at most
  the same size (or 512 KB for each file, before the compression, when that is
  more); at most 4 contents of one code file. A file has at most 4 MB, and all
  the files of a repository together at most **128 MB**: after a write, the
  oldest files over it go. Measured: 0.6 MB for 850 files of a usual web app
  and 14 MB for 10 000 files of 5 KB.
- With no secret of the user (13a) and with the variable of the tests, the run
  keeps nothing and finds nothing.

The map is the same byte for byte with no kept reply, with all of them and
with bad ones. A test sends each request of each example in another order, to
be sure that a reply depends on nothing else. There is no option; a person can
delete the folder at any time.

## The limits of a child

- **Time.** A request has **60 seconds for each file in it**, at least 60
  seconds (a Go package with `n` files has `n` times 60 seconds). The time
  counts from the reply before it, or from the first write to the child, to
  the end of the reply. At the limit the runner kills the group of the
  child.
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
  stops the run. The Go reader first finds the files of the package that
  stop a child (05a, "The parse child"), so that a hostile file costs only
  itself.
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
| D1100, D1101, D1107 | The messages; More than one child |
| D1104 | The kept replies |
| D986 | The outside commands (no `cargo`) |

# Related

- [The reader boundary](/spec/03a-reader-boundary.md)
- [The Rust reader: files, manifests, crates and tags](/spec/04a-rust-reader.md)
- [The Go reader](/spec/05a-go-reader.md)
