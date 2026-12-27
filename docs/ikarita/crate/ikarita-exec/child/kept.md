---
type: Part
title: "module ikarita-exec::child::kept"
description: "The replies that the tool keeps from one run to the next (03e, \"The kept replies\"; D1104), as the runner sees them: this crate writes no file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-exec`](../../ikarita-exec.md) › [module `ikarita-exec::child`](../child.md) › module `ikarita-exec::child::kept`

# module `ikarita-exec::child::kept`

- Kind: module
- Code: [`crates/exec/src/child/kept.rs`](../../../../../crates/exec/src/child/kept.rs)

## What it does

> The replies that the tool keeps from one run to the next (03e, "The kept
> replies"; D1104), as the runner sees them: this crate writes no file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/exec/src/child/kept.rs:7`](../../../../../crates/exec/src/child/kept.rs#L7)

## Used by

- [module `ikarita-exec::child::pool`](pool.md) · approximate · `use` line · [`crates/exec/src/child/pool.rs:13`](../../../../../crates/exec/src/child/pool.rs#L13)
- [module `ikarita-exec::language`](../language.md) · approximate · `use` line · [`crates/exec/src/language.rs:15`](../../../../../crates/exec/src/language.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_exec__child__kept["module kept"]:::this
  crate__ikarita_exec__child__pool["module pool"]
  crate__ikarita_exec__language["module language"]:::outside
  crate__ikarita_exec__child__kept -.-> crate__ikarita_model
  crate__ikarita_exec__child__pool -.-> crate__ikarita_exec__child__kept
  crate__ikarita_exec__language -.-> crate__ikarita_exec__child__kept
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
