---
type: Part
title: "module ikarita-core::request::outside"
description: "The boxes outside the App in the picture of a request: the databases, the services, the jobs and the other Apps, below the frame of the App (33a, \"The order\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::outside`

# module `ikarita-core::request::outside`

- Kind: module
- Code: [`crates/core/src/request/outside.rs`](../../../../../crates/core/src/request/outside.rs)

## What it does

> The boxes outside the App in the picture of a request: the databases,
> the services, the jobs and the other Apps, below the frame of the App
> (33a, "The order").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/outside.rs:7`](../../../../../crates/core/src/request/outside.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/request/outside.rs:10`](../../../../../crates/core/src/request/outside.rs#L10)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line · [`crates/core/src/request/outside.rs:11`](../../../../../crates/core/src/request/outside.rs#L11)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line · [`crates/core/src/request/outside.rs:9`](../../../../../crates/core/src/request/outside.rs#L9)

Indirect: 27 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/core/src/request/drawing.rs:10`](../../../../../crates/core/src/request/drawing.rs#L10)
- [module `ikarita-core::request::inside`](inside.md) · approximate · 3 relations of parts inside · [`crates/core/src/request/inside/layout.rs:14`](../../../../../crates/core/src/request/inside/layout.rs#L14)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:14`](../../../../../crates/core/src/request/level.rs#L14)
- [module `ikarita-core::request::repository`](repository.md) · approximate · 3 relations of parts inside · [`crates/core/src/request/repository/layout.rs:15`](../../../../../crates/core/src/request/repository/layout.rs#L15)
- [module `ikarita-core::request::work`](work.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/work/below.rs:9`](../../../../../crates/core/src/request/work/below.rs#L9)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__inside["module inside"]
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__outside["module outside"]:::this
  crate__ikarita_core__request__repository["module repository"]
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__request__work["module work"]
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__inside -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__outside -.-> crate__ikarita_model
  crate__ikarita_core__request__outside -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__outside -.-> crate__ikarita_core__places
  crate__ikarita_core__request__outside -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__repository -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__work -.-> crate__ikarita_core__request__outside
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
