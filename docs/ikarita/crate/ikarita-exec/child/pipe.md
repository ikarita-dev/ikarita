---
type: Part
title: "module ikarita-exec::child::pipe"
description: "The two pipes of a parse child (03e, \"The messages\"): the tool writes the next requests while the child works, so the child never waits, and neither side waits for the other with a full pipe."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-exec`](../../ikarita-exec.md) › [module `ikarita-exec::child`](../child.md) › module `ikarita-exec::child::pipe`

# module `ikarita-exec::child::pipe`

- Kind: module
- Code: [`crates/exec/src/child/pipe.rs`](../../../../../crates/exec/src/child/pipe.rs)

## What it does

> The two pipes of a parse child (03e, "The messages"): the tool writes the
> next requests while the child works, so the child never waits, and neither
> side waits for the other with a full pipe.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/exec/src/child/pipe.rs:11`](../../../../../crates/exec/src/child/pipe.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__child__pipe["module pipe"]:::this
  crate__ikarita_exec__child__pipe -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
