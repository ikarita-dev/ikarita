---
type: Part
title: "module ikarita-exec::child::serve"
description: "The parse child, on the side of the child (03e, \"The parse child\"): it limits its own memory where the system enforces it, writes its first line, serves the requests of one reader one at a time, and ends after the reply in which its work reaches `CHILD_WORK`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-exec`](../../ikarita-exec.md) › [module `ikarita-exec::child`](../child.md) › module `ikarita-exec::child::serve`

# module `ikarita-exec::child::serve`

- Kind: module
- Code: [`crates/exec/src/child/serve.rs`](../../../../../crates/exec/src/child/serve.rs)

## What it does

> The parse child, on the side of the child (03e, "The parse child"): it
> limits its own memory where the system enforces it, writes its first
> line, serves the requests of one reader one at a time, and ends after
> the reply in which its work reaches `CHILD_WORK`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/exec/src/child/serve.rs:8`](../../../../../crates/exec/src/child/serve.rs#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__child__serve["module serve"]:::this
  crate__ikarita_exec__child__serve -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
