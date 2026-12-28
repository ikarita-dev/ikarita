---
type: Part
title: "module ikarita-core::request::arrivals"
description: "The lines of the request to the boxes beside the way in whose files declare URLs too, for example the plugins of an App (33a, D1074)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::arrivals`

# module `ikarita-core::request::arrivals`

- Kind: module
- Code: [`crates/core/src/request/arrivals.rs`](../../../../../crates/core/src/request/arrivals.rs)

## What it does

> The lines of the request to the boxes beside the way in whose files
> declare URLs too, for example the plugins of an App (33a, D1074).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/arrivals.rs:6`](../../../../../crates/core/src/request/arrivals.rs#L6)
- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line · [`crates/core/src/request/arrivals.rs:8`](../../../../../crates/core/src/request/arrivals.rs#L8)
- [module `ikarita-core::request::router`](router.md) · approximate · `use` line · [`crates/core/src/request/arrivals.rs:9`](../../../../../crates/core/src/request/arrivals.rs#L9)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line · [`crates/core/src/request/arrivals.rs:10`](../../../../../crates/core/src/request/arrivals.rs#L10)

Indirect: 27 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line · [`crates/core/src/request/drawing.rs:8`](../../../../../crates/core/src/request/drawing.rs#L8)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__arrivals["module arrivals"]:::this
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__router["module router"]
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__request__arrivals -.-> crate__ikarita_model
  crate__ikarita_core__request__arrivals -.-> crate__ikarita_core__request__drawing
  crate__ikarita_core__request__arrivals -.-> crate__ikarita_core__request__router
  crate__ikarita_core__request__arrivals -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__arrivals
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
