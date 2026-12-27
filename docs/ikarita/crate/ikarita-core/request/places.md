---
type: Part
title: "module ikarita-core::request::places"
description: "The places of the picture of a request (33b, \"The core\"): the page only draws them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::places`

# module `ikarita-core::request::places`

- Kind: module
- Code: [`crates/core/src/request/places.rs`](../../../../../crates/core/src/request/places.rs)

## What it does

> The places of the picture of a request (33b, "The core"): the page only
> draws them.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/places.rs:12`](../../../../../crates/core/src/request/places.rs#L12)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/request/places.rs:7`](../../../../../crates/core/src/request/places.rs#L7)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line, path in the code · [`crates/core/src/request/places.rs:9`](../../../../../crates/core/src/request/places.rs#L9)
- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code · [`crates/core/src/request/places.rs:4`](../../../../../crates/core/src/request/places.rs#L4)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line, path in the code · [`crates/core/src/request/places.rs:5`](../../../../../crates/core/src/request/places.rs#L5)

Indirect: 26 more parts, through the parts above.

## Used by

- [module `ikarita-core::places`](../places.md) · approximate · path in the code · [`crates/core/src/places.rs:263`](../../../../../crates/core/src/places.rs#L263)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__places["module places"]:::this
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__places -.-> crate__ikarita_core__request__places
  crate__ikarita_core__request__places -.-> crate__ikarita_model
  crate__ikarita_core__request__places -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__places -.-> crate__ikarita_core__places
  crate__ikarita_core__request__places -.-> crate__ikarita_core__request__drawing
  crate__ikarita_core__request__places -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
