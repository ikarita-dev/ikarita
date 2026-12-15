---
type: Issue
title: "Many different paths in a hostile file make the facts add up"
description: "A hostile Rust file with a very large number of different paths made the reader keep one fact for each path. Settled with option 3: a budget of paths for each file and the child process (D163, ticket 22). Closed on 2026-12-15."
x-ikarita-issue-status: closed
x-ikarita-milestone: "M4"
tags: [ikarita, issue, m4, readers, memory]
generated: { by: "claude-code/claude-opus-5-5", at: "2026-12-15T23:04:00+09:00" }
---

A leftover of the second verification of the audit of milestone M1.
**Closed on 2026-12-15 by D163 and
[ticket 22](/build/tickets/22-parse-in-a-child-process.md)**, with
option 3 below. It is kept here so that nobody opens it again.

## How it is settled

- The reader keeps at most 10 000 code facts of one file (its different
  paths, its different `use` paths with their alias, its binding calls).
  Over the budget it keeps no more, and the map gets the entry `Rust
  files with paths over the limit of the map` for the file
  ([the relations](/spec/04c-rust-relations.md), "The budget of paths").
  The largest real file of 55 131 files of public crates has 3 120.
- The parse child is the last safety
  ([the parse in a child process](/issues/01-parse-in-a-child-process.md)).

Measured again on 2026-12-15 on macOS 27.2 (Apple silicon), with eight
files of 3 MB, each with 300 000 different paths (the generator of the
first measure is not in the repository): before, 2 758 MB; after, 538 MB
at the peak (one child) and 19 MB in the tool.

## What happened

The Rust reader keeps each different path of a scope one time. That is
correct for normal code. A hostile file can hold a very large number of
different paths, and then the facts of the file add up: the memory grows
with the size of the input, and nothing stops it before the limits of
the guard (2,000,000 tokens and 8 MiB for each file).

Measured on 2026-12-14 on macOS (Apple silicon), with eight hostile
files of this kind in one repository:

| Tool | Default settings | With `MallocLargeCache=0` |
| --- | --- | --- |
| Before the rework of the memory | about 3.4 GB | about 1.0 GB |
| After the rework of the memory | about 2.9 GB | about 0.55 GB |

The result of the tool is correct. Only the memory is the problem, and
only with input that a person made to attack the tool.

## Options

1. **A budget for the paths of one file or one repository.** Over the
   budget, the reader stops to collect paths and the map gets an entry
   that says so, as the patterns do with their budget
   ([Entry-point patterns](/spec/03c-patterns.md)). This needs a number
   and a text in the spec.
2. **Only the child process.** A limit of the memory of the child stops
   the run. This is simple, but one hostile file then stops the whole
   map, not only its own facts.
3. Both: the budget keeps the map useful, and the child is the last
   safety.

## Related

- [The parse in a child process (D156)](/issues/01-parse-in-a-child-process.md)
- [The Rust reader: relations](/spec/04c-rust-relations.md)
- [Audit of milestone M1](/audit/2026-12-13-m1-audit.md)
