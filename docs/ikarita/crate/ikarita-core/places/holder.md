---
type: Part
title: "module ikarita-core::places::holder"
description: "The open folder at the top of a picture (33c, D839): `src/` of a crate is there one time, as a frame around its parts."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::holder`

# module `ikarita-core::places::holder`

- Kind: module
- Code: [`crates/core/src/places/holder.rs`](../../../../../crates/core/src/places/holder.rs)

## What it does

> The open folder at the top of a picture (33c, D839): `src/` of a crate is
> there one time, as a frame around its parts.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/places/holder.rs:8`](../../../../../crates/core/src/places/holder.rs#L8)
- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/holder.rs:4`](../../../../../crates/core/src/places/holder.rs#L4)
- [module `ikarita-core::places::layout`](layout.md) · approximate · `use` line · [`crates/core/src/places/holder.rs:5`](../../../../../crates/core/src/places/holder.rs#L5)
- [module `ikarita-core::places::rows`](rows.md) · approximate · `use` line · [`crates/core/src/places/holder.rs:6`](../../../../../crates/core/src/places/holder.rs#L6)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line, path in the code · [`crates/core/src/places/holder.rs:9`](../../../../../crates/core/src/places/holder.rs#L9)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:5`](../../../../../crates/core/src/places/output.rs#L5)
- [module `ikarita-core::places::routes`](routes.md) · approximate · `use` line · [`crates/core/src/places/routes.rs:9`](../../../../../crates/core/src/places/routes.rs#L9)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__holder["module holder"]:::this
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__routes["module routes"]
  crate__ikarita_core__places__rows["module rows"]
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__places__holder -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__holder -.-> crate__ikarita_core__places__items
  crate__ikarita_core__places__holder -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__holder -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__holder -.-> crate__ikarita_core__request
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__holder
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__holder
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
