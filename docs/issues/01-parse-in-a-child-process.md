---
type: Issue
title: "The parse in a child process (D156)"
description: "On macOS, a hostile repository still makes the tool use some gigabytes of memory. The owner decided (D156) that the readers parse in a child process before the share service is built. Settle it in milestone M4."
x-ikarita-issue-status: open
x-ikarita-milestone: "M4"
tags: [ikarita, issue, m4, readers, memory]
generated: { by: "claude-code/claude-fable-5-2", at: "2026-12-14T21:03:51+09:00" }
---

This issue is the work that decision D156 of
[the decisions](/decisions.md) asks for. It is not specified yet.
**Settle it before step 19, [the share service](/build/tickets/19-share-service.md).**

## What happens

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
