---
type: Issue
title: "The parse in a child process (D156)"
description: "On macOS, a hostile repository made the tool use some gigabytes of memory. The readers now parse in a child process (D156, D163, ticket 22). Closed on 2026-12-15."
x-ikarita-issue-status: closed
x-ikarita-milestone: "M4"
tags: [ikarita, issue, m4, readers, memory]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:04:00+09:00" }
---

This issue is the work that decision D156 of
[the decisions](/decisions.md) asks for.
**Closed on 2026-12-15 by D163 and
[ticket 22](/build/tickets/22-parse-in-a-child-process.md).** It is kept
here so that nobody opens it again.

## How it is settled

- The Rust and Go readers parse in the parse child of
  [the command runner](/spec/03e-command-runner.md): the tool itself,
  started again with `__parse-child <reader>`. A child ends after
  1 000 000 tokens of work, so the system takes its memory back.
- The limits of a child: 60 seconds for each file of a request; on Linux
  an address space of 4 GiB. macOS enforces no memory limit
  (`setrlimit` gives `EINVAL`, measured), so there the child gives its
  memory back when it ends.
- When a child stops, only the files that it was parsing are lost: they
  get the entry `files too large or too deeply nested to read`, and the
  map goes on (D163).
- The stack of 1 GiB of the Rust reader stays, in the child: it is
  virtual memory, and the guard and its proof depend on it
  ([the modules](/spec/04b-rust-modules.md)).

Measured again on 2026-12-15 on macOS 27.2 (Apple silicon), with inputs
of the same kind (the generators of the first measure are not in the
repository): the peak of the tool and all its children.

| Input | Before | After |
| --- | --- | --- |
| A crate of 1 030 Rust files (13 crates of public crates) | 46 MB, 1.39 s | 38 MB, 1.19 s |
| Eight hostile Rust files of 1.8 MB each | 4 053 MB | 730 MB (the tool 4 MB) |
| Eight hostile Go files of 1.8 MB each | 2 905 MB | 758 MB (the tool 4 MB) |

The peak after is one child with one hostile file; its memory goes back
to the system when it ends.

## What happened

The Rust and Go readers free their memory after each file. On macOS with
default settings, the allocator of the system keeps the freed large
blocks, so the memory of the tool still grows with hostile input.

Measured on 2026-12-14 on macOS (Apple silicon), after the rework of the
memory of the readers:

| Input | Default settings | With `MallocLargeCache=0` |
| --- | --- | --- |
| A normal crate of 300 files, with six pattern libraries | 16 MB | not measured |
| Eight hostile Rust files of 2.7 MB each | about 4.5 GB | about 0.7 GB |
| Eight hostile Go files | about 6.9 GB | about 1.0 GB |

A normal repository does not have this problem. Linux was not measured.

## The decision

D156: the memory on macOS with a hostile repository is a known limit for
now. Before the share service is built, **the readers parse the Rust and
Go files in a child process**, so that the system takes all the memory
back when the child ends.

The three options that the owner did not choose: a restart of the tool
with the cache of the allocator off; another allocator (a new library);
accept the limit for ever.

## What the work needs

- A change of [the command runner](/spec/03e-command-runner.md) (`03e`):
  today the tool starts only `cargo metadata`, `go list` and git. The
  child process is the tool itself.
- A decision on the limits of the child: memory, time, and what the map
  says when the child stops (the entry of a file that the reader cannot
  read exists already).
- The child also protects against a stack overflow in a parser. It is
  the second layer behind the guard of the Rust reader. Decide if the
  large stack of the reader thread (1 GiB) stays.
- A ticket in [the build map](/build/map.md) and its place in
  [the build order](/spec/16c-build-order.md) (D152 fixes 21 steps).

## Related

- [Many different paths in a hostile file](/issues/02-many-paths-in-a-hostile-file.md): the same subject, and one design can cover both.
- [The Rust reader](/spec/04a-rust-reader.md)
- [The Go reader](/spec/05a-go-reader.md)
- [Audit of milestone M1](/audit/2026-12-13-m1-audit.md)
