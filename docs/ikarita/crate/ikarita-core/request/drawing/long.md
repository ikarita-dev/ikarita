---
type: Part
title: "module ikarita-core::request::drawing::long"
description: "The pictures with a long list: its rows are in as many columns as show the picture the largest."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::drawing`](../drawing.md) › module `ikarita-core::request::drawing::long`

# module `ikarita-core::request::drawing::long`

- Kind: module
- Code: [`crates/core/src/request/drawing/long.rs`](../../../../../../crates/core/src/request/drawing/long.rs)

## What it does

> The pictures with a long list: its rows are in as many columns as show the
> picture the largest.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/request/drawing/long.rs:5`](../../../../../../crates/core/src/request/drawing/long.rs#L5)
- [module `ikarita-core::request::inside`](../inside.md) · approximate · `use` line, path in the code · [`crates/core/src/request/drawing/long.rs:7`](../../../../../../crates/core/src/request/drawing/long.rs#L7)
- [module `ikarita-core::request::outside`](../outside.md) · approximate · `use` line, path in the code · [`crates/core/src/request/drawing/long.rs:7`](../../../../../../crates/core/src/request/drawing/long.rs#L7)
- [module `ikarita-core::request::repository`](../repository.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/request/drawing/long.rs:7`](../../../../../../crates/core/src/request/drawing/long.rs#L7)
- [module `ikarita-core::request::shapes`](../shapes.md) · approximate · `use` line · [`crates/core/src/request/drawing/long.rs:6`](../../../../../../crates/core/src/request/drawing/long.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__drawing__long["module long"]:::this
  crate__ikarita_core__request__inside["module inside"]:::outside
  crate__ikarita_core__request__outside["module outside"]:::outside
  crate__ikarita_core__request__repository["module repository"]:::outside
  crate__ikarita_core__request__shapes["module shapes"]:::outside
  crate__ikarita_core__request__drawing__long -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__drawing__long -.-> crate__ikarita_core__request__inside
  crate__ikarita_core__request__drawing__long -.-> crate__ikarita_core__request__outside
  crate__ikarita_core__request__drawing__long -.-> crate__ikarita_core__request__repository
  crate__ikarita_core__request__drawing__long -.-> crate__ikarita_core__request__shapes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
