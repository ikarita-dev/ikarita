---
type: Part
title: "module ikarita-core::places::routes"
description: "The parts of the route of each line (08b): a line in one row, and for a line between rows its passes, its gates and the spread of the lines side by side in one space."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::routes`

# module `ikarita-core::places::routes`

- Kind: module
- Code: [`crates/core/src/places/routes.rs`](../../../../../crates/core/src/places/routes.rs)

## What it does

> The parts of the route of each line (08b): a line in one row, and for
> a line between rows its passes, its gates and the spread of the lines
> side by side in one space.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::places::frame`](frame.md) · approximate · `use` line, path in the code · [`crates/core/src/places/routes.rs:8`](../../../../../crates/core/src/places/routes.rs#L8)
- [module `ikarita-core::places::holder`](holder.md) · approximate · `use` line · [`crates/core/src/places/routes.rs:9`](../../../../../crates/core/src/places/routes.rs#L9)
- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/routes.rs:10`](../../../../../crates/core/src/places/routes.rs#L10)
- [module `ikarita-core::places::layout`](layout.md) · approximate · `use` line · [`crates/core/src/places/routes.rs:11`](../../../../../crates/core/src/places/routes.rs#L11)
- [module `ikarita-core::places::rows`](rows.md) · approximate · `use` line, path in the code · [`crates/core/src/places/routes.rs:12`](../../../../../crates/core/src/places/routes.rs#L12)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-core::places::now`](now.md) · approximate · `use` line, path in the code · [`crates/core/src/places/now.rs:17`](../../../../../crates/core/src/places/now.rs#L17)
- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:10`](../../../../../crates/core/src/places/output.rs#L10)
- [module `ikarita-core::places::path`](path.md) · approximate · `use` line, path in the code · [`crates/core/src/places/path.rs:9`](../../../../../crates/core/src/places/path.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places__frame["module frame"]
  crate__ikarita_core__places__holder["module holder"]
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]
  crate__ikarita_core__places__now["module now"]
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__path["module path"]
  crate__ikarita_core__places__routes["module routes"]:::this
  crate__ikarita_core__places__rows["module rows"]
  crate__ikarita_core__places__now -.-> crate__ikarita_core__places__routes
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__routes
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__routes
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__frame
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__holder
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__items
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__rows
  classDef this stroke-width:3px
```
