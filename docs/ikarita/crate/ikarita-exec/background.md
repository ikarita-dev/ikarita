---
type: Part
title: "module ikarita-exec::background"
description: "Work that nobody waits for (13a, \"The map of the next compared point\"): the tool starts itself again, with no terminal and a low priority."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-exec`](../ikarita-exec.md) › module `ikarita-exec::background`

# module `ikarita-exec::background`

- Kind: module
- Code: [`crates/exec/src/background.rs`](../../../../crates/exec/src/background.rs)

## What it does

> Work that nobody waits for (13a, "The map of the next compared point"): the
> tool starts itself again, with no terminal and a low priority. The input of
> that run is a pipe that this process holds: when it closes, also because
> this process ended in any way, the run stops by itself, with its children.

## Entry points and pages

None.

## Uses

- [module `ikarita-exec::call`](call.md) · approximate · `use` line · [`crates/exec/src/background.rs:13`](../../../../crates/exec/src/background.rs#L13)
- [module `ikarita-exec::child`](child.md) · approximate · `use` line · [`crates/exec/src/background.rs:14`](../../../../crates/exec/src/background.rs#L14)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_exec__background["module background"]:::this
  crate__ikarita_exec__call["module call"]
  crate__ikarita_exec__child["module child"]
  crate__ikarita_exec__background -.-> crate__ikarita_exec__call
  crate__ikarita_exec__background -.-> crate__ikarita_exec__child
  classDef this stroke-width:3px
```
