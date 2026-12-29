---
type: Part
title: "module ikarita-core::not_read"
description: "The languages that no reader reads (D209, D230): the core counts the files of the tree by their extension, with a fixed table, and leaves out the files in a skipped path (03a)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::not_read`

# module `ikarita-core::not_read`

- Kind: module
- Code: [`crates/core/src/not_read.rs`](../../../../crates/core/src/not_read.rs)

## What it does

> The languages that no reader reads (D209, D230): the core counts the
> files of the tree by their extension, with a fixed table, and leaves
> out the files in a skipped path (03a). A language whose reader comes
> later leaves the table with that reader.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/not_read.rs:8`](../../../../crates/core/src/not_read.rs#L8)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:23`](../../../../crates/core/src/build.rs#L23)
- [module `ikarita-core::outside`](outside.md) · approximate · `use` line · [`crates/core/src/outside.rs:10`](../../../../crates/core/src/outside.rs#L10)
- [module `ikarita-core::tree`](tree.md) · approximate · 1 relation of a part inside · [`crates/core/src/tree/reasons.rs:14`](../../../../crates/core/src/tree/reasons.rs#L14)

Indirect: 28 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__not_Uread["module not_read"]:::this
  crate__ikarita_core__outside["module outside"]
  crate__ikarita_core__tree["module tree"]
  crate__ikarita_core__build -.-> crate__ikarita_core__not_Uread
  crate__ikarita_core__not_Uread -.-> crate__ikarita_model
  crate__ikarita_core__outside -.-> crate__ikarita_core__not_Uread
  crate__ikarita_core__tree -.-> crate__ikarita_core__not_Uread
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
