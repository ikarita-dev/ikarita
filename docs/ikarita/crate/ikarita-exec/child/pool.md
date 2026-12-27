---
type: Part
title: "module ikarita-exec::child::pool"
description: "The parse children of one reader (03e, \"More than one child\"; D1101): one child for a small repository, and more of them, up to the cores of the computer, when there is work for them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-exec`](../../ikarita-exec.md) › [module `ikarita-exec::child`](../child.md) › module `ikarita-exec::child::pool`

# module `ikarita-exec::child::pool`

- Kind: module
- Code: [`crates/exec/src/child/pool.rs`](../../../../../crates/exec/src/child/pool.rs)

## What it does

> The parse children of one reader (03e, "More than one child"; D1101): one
> child for a small repository, and more of them, up to the cores of the
> computer, when there is work for them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/exec/src/child/pool.rs:10`](../../../../../crates/exec/src/child/pool.rs#L10)
- [module `ikarita-exec::child::kept`](kept.md) · approximate · `use` line · [`crates/exec/src/child/pool.rs:12`](../../../../../crates/exec/src/child/pool.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__child__kept["module kept"]
  crate__ikarita_exec__child__pool["module pool"]:::this
  crate__ikarita_exec__child__pool -.-> crate__ikarita_model
  crate__ikarita_exec__child__pool -.-> crate__ikarita_exec__child__kept
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
