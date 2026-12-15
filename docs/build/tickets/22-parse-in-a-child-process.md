---
type: Ticket
title: "The parse in a child process"
description: "Builds the parse child: the Rust and Go readers parse their files in a child process that gives its memory back when it ends, a stop of a child loses only its files, and a budget of paths keeps the facts of a hostile Rust file small."
x-wayfinder-type: task
x-wayfinder-status: resolved
x-wayfinder-blocked-by: ["05", "06", "07", "09"]
x-ikarita-milestone: "M4"
tags: [ikarita, build, m4]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:04:00+09:00" }
---

## Question

Build the parse in a child process (D156, D163): the Rust and Go readers
parse their files in a child process, the tool itself, so that the
system takes back the memory of a parse, and a crash of a parser loses
only its files. Settle the paths of a hostile file with a budget.

This is step 22 of [the build order](/spec/16c-build-order.md), in
milestone M4 of [the build map](/build/map.md). It comes after step 18
and before step 19 (D163). It settles
[issue 01](/issues/01-parse-in-a-child-process.md) and
[issue 02](/issues/02-many-paths-in-a-hostile-file.md).

## Spec files

- [The command runner](/spec/03e-command-runner.md) (`03e`), "The parse child"
- [The Rust reader: modules](/spec/04b-rust-modules.md) (`04b`), "The parse child" and "The memory of the reader"
- [The Rust reader: relations](/spec/04c-rust-relations.md) (`04c`), "The budget of paths"
- [The Go reader](/spec/05a-go-reader.md) (`05a`), "The parse child"
- [The reader boundary](/spec/03a-reader-boundary.md) (`03a`)

## Blocked by

- [The Rust reader: crates and modules](/build/tickets/05-rust-reader-crates-modules.md)
- [The Rust reader: relations](/build/tickets/06-rust-reader-relations.md)
- [The Go reader](/build/tickets/07-go-reader.md)
- [The patterns](/build/tickets/09-patterns.md)

## Acceptance

The line of step 22 in `16c`.

## Checks

- the checks of step 22 in [`16c`](/spec/16c-build-order.md).

## Expected files

None.

## Answer

Built on `feat/step-22-parse-child`.

- **The child.** `ikarita-exec` starts the executable of the tool with
  `__parse-child <reader>` in the root of the tree, with an empty
  environment, pipes, its own process group (killed on a signal), a
  first line with the protocol and the version, and one JSON line for
  each request and reply. A child ends after 1 000 000 tokens of work; a
  request has 60 seconds for each file; on Linux the child limits its
  address space to 4 GiB. A child that stops is started again one time
  for the same request; a second stop, or the time limit, makes the
  files of the request refused (`files too large or too deeply nested to
  read`), and the map goes on. The Rust reader sends one file for each
  request; the Go reader one package, and on a stop it finds the files
  that stop a child, one at a time. With no child (the library, the
  tests of a crate), each reader serves its own requests with the same
  code.
- **macOS has no memory limit**: `setrlimit` of `RLIMIT_AS` and
  `RLIMIT_DATA` gives `EINVAL` on macOS 27.2, and an allocation of 2 GiB
  still works. There the child gives its memory back when it ends.
- **The stack of 1 GiB stays**, in the child (and for the walk): it is
  virtual memory, the proof of the guard is relative to it, and the
  guard keeps the result the same in each build (`04b`).
- **The budget of paths**: 10 000 code facts for each Rust file, with
  the entry `Rust files with paths over the limit of the map`. The
  largest real file of 55 131 files of public crates has 3 120; a file
  of this repository at most 59. The code of a test module is no longer
  collected.
- The reply of a file of deeply nested modules is deep JSON: the reader
  reads it with no limit of depth of `serde_json` (feature
  `unbounded_depth`), on its large stack; the guard bounds the depth.

**Measures** on 2026-12-15, macOS 27.2 (Apple silicon), release builds,
`ikarita map` with `CI=true`. Time is the median of 7 runs. Memory is the
peak of the sum of the resident memory of the tool and all its children
(sampled each 20 ms), and for the hostile files `/usr/bin/time -l` of the
tool before.

| Input | Time before | Time after | Memory before | Memory after |
| --- | --- | --- | --- | --- |
| This repository | 0.29 s | 0.34 s (a second series: 0.28 s, and 0.30 s with no child) | 16 MB | 16–23 MB |
| 13 crates of the registry, 1 030 Rust files | 1.39 s | 1.19 s | 42–46 MB | 37–38 MB |
| `golang.org/x/net`, 741 Go files | 0.43 s | 0.44 s | 44–45 MB | 46–48 MB |
| `example-fleet` | 0.17 s | 0.19 s | 10–21 MB | 12–32 MB |
| `example-shop` | 0.11 s | 0.11 s | 7–22 MB | 6–35 MB |
| 8 Rust files of 1.8 MB (`x;` repeated) | 4.8 s | 4.8 s | 4 053 MB | 730 MB (tool 4 MB) |
| 8 Rust files of 3 MB, 300 000 different paths each | 3.6 s | 3.2 s | 2 758 MB | 538 MB (tool 19 MB) |
| 8 Go files of 1.8 MB, one package each | 17.8 s | 17.8 s | 2 905 MB | 758 MB (tool 4 MB) |

The maps of the five normal inputs and of the two first hostile inputs
are the same, byte for byte, before and after; the map of the files of
many paths has the new entry. The memory of the small examples is mostly
`cargo metadata`, which runs at the same time; the samples vary.

## Related

- [Build map — ikarita v0](/build/map.md)
- [The build order](/spec/16c-build-order.md)
- [The repository of ikarita](/spec/16a-repository.md)
- [The tests and the release](/spec/16b-tests-release.md)
