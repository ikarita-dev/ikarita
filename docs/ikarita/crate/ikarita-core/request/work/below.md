---
type: Part
title: "module ikarita-core::request::work::below"
description: "The services of the rows stand below the open folder of the helpers, in the order of the rows; each other box outside the App is at their left."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::below`

# module `ikarita-core::request::work::below`

- Kind: module
- Code: [`crates/core/src/request/work/below.rs`](../../../../../../crates/core/src/request/work/below.rs)

## What it does

> The services of the rows stand below the open folder of the helpers, in the order of the rows; each other box outside the App is at their left.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/work/below.rs:5`](../../../../../../crates/core/src/request/work/below.rs#L5)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/request/work/below.rs:7`](../../../../../../crates/core/src/request/work/below.rs#L7)
- [module `ikarita-core::request::layout`](../layout.md) · approximate · `use` line · [`crates/core/src/request/work/below.rs:8`](../../../../../../crates/core/src/request/work/below.rs#L8)
- [module `ikarita-core::request::outside`](../outside.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/below.rs:9`](../../../../../../crates/core/src/request/work/below.rs#L9)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/work/below.rs:10`](../../../../../../crates/core/src/request/work/below.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__layout["module layout"]:::outside
  crate__ikarita_core__request__outside["module outside"]:::outside
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__work__below["module below"]:::this
  crate__ikarita_core__request__work__below -.-> crate__ikarita_model
  crate__ikarita_core__request__work__below -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__work__below -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__work__below -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__work__below -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
