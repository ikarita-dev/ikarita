---
type: Part
title: "module ikarita-core::request::inside::columns"
description: "The columns of the picture with each file of a full folder (33i): the rows of the short picture keep their places, and the others come below them and in more columns."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::columns`

# module `ikarita-core::request::inside::columns`

- Kind: module
- Code: [`crates/core/src/request/inside/columns.rs`](../../../../../../crates/core/src/request/inside/columns.rs)

## What it does

> The columns of the picture with each file of a full folder (33i): the rows
> of the short picture keep their places, and the others come below them and
> in more columns.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/inside/columns.rs:5`](../../../../../../crates/core/src/request/inside/columns.rs#L5)
- [module `ikarita-core::request::inside::layout`](layout.md) · approximate · `use` line · [`crates/core/src/request/inside/columns.rs:7`](../../../../../../crates/core/src/request/inside/columns.rs#L7)
- [module `ikarita-core::request::layout`](../layout.md) · approximate · `use` line · [`crates/core/src/request/inside/columns.rs:9`](../../../../../../crates/core/src/request/inside/columns.rs#L9)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/inside/columns.rs:10`](../../../../../../crates/core/src/request/inside/columns.rs#L10)

Indirect: 21 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__inside__columns["module columns"]:::this
  crate__ikarita_core__request__inside__layout["module layout"]
  crate__ikarita_core__request__layout["module layout"]:::outside
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__inside__columns -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__columns -.-> crate__ikarita_core__request__inside__layout
  crate__ikarita_core__request__inside__columns -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__inside__columns -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
