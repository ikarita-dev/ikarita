---
type: Part
title: "crate ikarita-exec"
description: "The only code that starts an outside program, with its time limit and its environment."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ikarita-exec`

# crate `ikarita-exec`

- Kind: crate
- Output: library
- Code: [`crates/exec/src/lib.rs`](../../../crates/exec/src/lib.rs)

## What it does

The `description` in `Cargo.toml`: The only code that starts an outside program, with its time limit and its environment.

The doc comment:

> The only code that starts an outside program, with its time limit and
> its environment (16a): the `CommandRunner` of `go` (03e),
> the general runner with a time limit for the other programs (10a), and
> the start of the program that opens the browser (10c).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](ikarita-model.md) · exact · Cargo dependency, and 7 relations of parts inside · [`crates/exec/Cargo.toml:11`](../../../crates/exec/Cargo.toml#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [crate `ikarita`](ikarita.md) · exact · Cargo dependency, path in the code, and 18 relations of parts inside · [`Cargo.toml:88`](../../../Cargo.toml#L88)
- [crate `ikarita-git`](ikarita-git.md) · exact · Cargo dependency, `use` line, path in the code, and 1 relation of a part inside · [`crates/git/Cargo.toml:11`](../../../crates/git/Cargo.toml#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita("crate ikarita · library, binary")
  crate__ikarita_exec("crate ikarita-exec · library"):::this
  crate__ikarita_git("crate ikarita-git · library")
  crate__ikarita_model("crate ikarita-model · library")
  crate__ikarita --> crate__ikarita_exec
  crate__ikarita_exec --> crate__ikarita_model
  crate__ikarita_git --> crate__ikarita_exec
  classDef this stroke-width:3px
```

## Inside

This part has 10 parts inside, 2 related parts outside and 14 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-exec::background`](ikarita-exec/background.md) · Work that nobody waits for (13a, "The map of the next compared point"): the tool starts itself again, with no terminal and a low priority. · uses 2, used by 0
- [module `ikarita-exec::language`](ikarita-exec/language.md) · The `CommandRunner` of `go` (03e): the permitted arguments, the search on the PATH, the folder of the tree, the environment, the time limit of 60 seconds, and the removal of the root from the standard error. · uses 6, used by 0
- [module `ikarita-exec::launch`](ikarita-exec/launch.md) · The start of a program that may keep running, for the program that opens the browser (10c, "The browser"): an empty standard input, the output to nowhere, and a wait of at most a time. · uses 0, used by 1
- [module `ikarita-exec::leave`](ikarita-exec/leave.md) · A run of the tool that continues after the command returns (23c): the command starts the tool again and waits; the second run prints the result, leaves the terminal and the streams of the command, and says so. · uses 0, used by 0
- [module `ikarita-exec::regular`](ikarita-exec/regular.md) · The read of a small regular file that can be hostile: a symbolic link, a FIFO, a socket or a device at its path is not read, the read never waits, and it stops after the limit. · uses 0, used by 0

### Row 2

- [module `ikarita-exec::child`](ikarita-exec/child.md) · The parse child, on the side of the tool (03e, "The parse child"; D156, D163): the tool starts itself as a child, sends it the requests of a reader ahead of the replies, and reads each reply, with a time limit. · uses 2, used by 2

### Row 3

- [module `ikarita-exec::arguments`](ikarita-exec/arguments.md) · The arguments that the runner permits (03e), and the name of a call. · uses 1, used by 1
- [module `ikarita-exec::call`](ikarita-exec/call.md) · The general runner (16a, 10a): it starts one outside program, found on the PATH, in a folder, with an empty standard input, the environment of the person plus the variables of the call, and a time limit. · uses 1, used by 4
- [module `ikarita-exec::search`](ikarita-exec/search.md) · The folders where the tool looks for a program (03e, 11b, D1082): the absolute folders of the `PATH` that are not in the repository. · uses 1, used by 2
- [module `ikarita-exec::strip`](ikarita-exec/strip.md) · The removal of the root of the tree from a text (03a, 03e): each occurrence of the root followed by `/`, and of the root after its symbolic links are resolved. · uses 0, used by 1
