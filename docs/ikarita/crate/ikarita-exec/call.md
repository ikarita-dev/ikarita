---
type: Part
title: "module ikarita-exec::call"
description: "The general runner (16a, 10a): it starts one outside program, found on the PATH, in a folder, with an empty standard input, the environment of the person plus the variables of the call, and a time limit."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::call`

# module `ikarita-exec::call`

- Kind: module
- Code: [`crates/exec/src/call.rs`](../../../../crates/exec/src/call.rs)

## What it does

> The general runner (16a, 10a): it starts one outside program, found on
> the PATH, in a folder, with an empty standard input, the environment of
> the person plus the variables of the call, and a time limit.
>
> Each call runs in its own process group. When the program stops, and at
> the time limit, the runner kills the whole group, so that no program
> that the call started stays. The runner reads both pipes in the thread
> of the caller with `poll`: no thread waits for a pipe after `run`.

## Entry points and pages

None.

## Uses

- [module `ikarita-exec::search`](search.md) · approximate · `use` line · [`crates/exec/src/call.rs:21`](../../../../crates/exec/src/call.rs#L21)

## Used by

- [module `ikarita-exec::background`](background.md) · approximate · `use` line · [`crates/exec/src/background.rs:13`](../../../../crates/exec/src/background.rs#L13)
- [module `ikarita-exec::child`](child.md) · approximate · `use` line · [`crates/exec/src/child.rs:21`](../../../../crates/exec/src/child.rs#L21)
- [module `ikarita-exec::language`](language.md) · approximate · `use` line, path in the code · [`crates/exec/src/language.rs:14`](../../../../crates/exec/src/language.rs#L14)
- [module `ikarita-exec::search`](search.md) · approximate · `use` line · [`crates/exec/src/search.rs:12`](../../../../crates/exec/src/search.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec__background["module background"]
  crate__ikarita_exec__call["module call"]:::this
  crate__ikarita_exec__child["module child"]
  crate__ikarita_exec__language["module language"]
  crate__ikarita_exec__search["module search"]
  crate__ikarita_exec__background -.-> crate__ikarita_exec__call
  crate__ikarita_exec__call -.-> crate__ikarita_exec__search
  crate__ikarita_exec__child -.-> crate__ikarita_exec__call
  crate__ikarita_exec__language -.-> crate__ikarita_exec__call
  crate__ikarita_exec__search -.-> crate__ikarita_exec__call
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_exec__call ["module call"]
    crate__ikarita_exec__call__pipe["module pipe"]
    crate__ikarita_exec__call__running["module running"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-exec::call::pipe`](call/pipe.md) · One output pipe of a program: its bytes so far, and the pipe until it closes. · uses 0, used by 0
- [module `ikarita-exec::call::running`](call/running.md) · The record of the children that run now, so that a signal can stop them (03e, 10a). · uses 0, used by 0
