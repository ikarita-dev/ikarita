---
type: Part
title: "module ikarita-core::request::work::routes"
description: "The routes of the lines from the rows of the open folder of the helpers: from one row down to the next, and around the small boxes at the side."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::routes`

# module `ikarita-core::request::work::routes`

- Kind: module
- Code: [`crates/core/src/request/work/routes.rs`](../../../../../../crates/core/src/request/work/routes.rs)

## What it does

> The routes of the lines from the rows of the open folder of the helpers: from one row down to the next, and around the small boxes at the side.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/work/routes.rs:3`](../../../../../../crates/core/src/request/work/routes.rs#L3)
- [module `ikarita-core::request::drawing`](../drawing.md) · approximate · `use` line · [`crates/core/src/request/work/routes.rs:5`](../../../../../../crates/core/src/request/work/routes.rs#L5)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/work/routes.rs:6`](../../../../../../crates/core/src/request/work/routes.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__drawing["module drawing"]:::outside
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__work__routes["module routes"]:::this
  crate__ikarita_core__request__work__routes -.-> crate__ikarita_model
  crate__ikarita_core__request__work__routes -.-> crate__ikarita_core__request__drawing
  crate__ikarita_core__request__work__routes -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
