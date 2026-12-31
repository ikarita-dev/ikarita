---
type: Part
title: "module ikarita-core::request::inside::layout"
description: "Gives the places of an open folder: who asks it at the left, the folder, and what it uses at the right."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::inside`](../inside.md) › module `ikarita-core::request::inside::layout`

# module `ikarita-core::request::inside::layout`

- Kind: module
- Code: [`crates/core/src/request/inside/layout.rs`](../../../../../../crates/core/src/request/inside/layout.rs)

## What it does

The description file:

> Gives the places of an open folder: who asks it at the left, the folder, and what it uses at the right.

Written by claude-code/claude-opus-5-6 on 2026-12-27, for commit b861aef. The code changed after this text.

The doc comment:

> The places of the picture of an open folder (33i): who asks it, the
> folder, what it uses, from the left to the right.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/inside/layout.rs:6`](../../../../../../crates/core/src/request/inside/layout.rs#L6)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/request/inside/layout.rs:9`](../../../../../../crates/core/src/request/inside/layout.rs#L9)
- [module `ikarita-core::request::layout`](../layout.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/layout.rs:10`](../../../../../../crates/core/src/request/inside/layout.rs#L10)
- [module `ikarita-core::request::outside`](../outside.md) · approximate · `use` line, path in the code · [`crates/core/src/request/inside/layout.rs:11`](../../../../../../crates/core/src/request/inside/layout.rs#L11)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/inside/layout.rs:12`](../../../../../../crates/core/src/request/inside/layout.rs#L12)

## Used by

- [module `ikarita-core::request::drawing`](../drawing.md) · approximate · path in the code · [`crates/core/src/request/drawing.rs:55`](../../../../../../crates/core/src/request/drawing.rs#L55)
- [module `ikarita-core::request::inside::columns`](columns.md) · approximate · `use` line · [`crates/core/src/request/inside/columns.rs:5`](../../../../../../crates/core/src/request/inside/columns.rs#L5)
- [module `ikarita-core::request::inside::rows`](rows.md) · approximate · `use` line · [`crates/core/src/request/inside/rows.rs:10`](../../../../../../crates/core/src/request/inside/rows.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__drawing["module drawing"]:::outside
  crate__ikarita_core__request__inside__columns["module columns"]
  crate__ikarita_core__request__inside__layout["module layout"]:::this
  crate__ikarita_core__request__inside__rows["module rows"]
  crate__ikarita_core__request__layout["module layout"]:::outside
  crate__ikarita_core__request__outside["module outside"]:::outside
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__inside__layout
  crate__ikarita_core__request__inside__columns -.-> crate__ikarita_core__request__inside__layout
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_model
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__inside__layout -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__inside__rows -.-> crate__ikarita_core__request__inside__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
