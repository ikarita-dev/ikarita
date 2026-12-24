---
type: Part
title: "module ikarita-core::tree::homes"
description: "Finds the row of each part in the list \"Parts\": its folder, its file or a row under one of them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::tree`](../tree.md) › module `ikarita-core::tree::homes`

# module `ikarita-core::tree::homes`

- Kind: module
- Code: [`crates/core/src/tree/homes.rs`](../../../../../crates/core/src/tree/homes.rs)

## What it does

The description file:

> Finds the row of each part in the list "Parts": its folder, its file or a row under one of them.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 94e2196.

The doc comment:

> The row of each part (12d, "The row of a part"; D753): the row of its
> folder, or the row of its file. A part with no row is outside the
> folder: a database, a service or a job.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/tree/homes.rs:7`](../../../../../crates/core/src/tree/homes.rs#L7)

## Used by

- [module `ikarita-core::tree::rows`](rows.md) · approximate · `use` line · [`crates/core/src/tree/rows.rs:10`](../../../../../crates/core/src/tree/rows.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__tree__homes["module homes"]:::this
  crate__ikarita_core__tree__rows["module rows"]
  crate__ikarita_core__tree__homes -.-> crate__ikarita_model
  crate__ikarita_core__tree__rows -.-> crate__ikarita_core__tree__homes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
