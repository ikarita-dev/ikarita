---
type: Part
title: "module ikarita-core::places::layout"
description: "Placing the rows (08a, \"Placing the rows\", \"The extra space next to the frame\") and the order in a row (08a, \"The order in a row\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::layout`

# module `ikarita-core::places::layout`

- Kind: module
- Code: [`crates/core/src/places/layout.rs`](../../../../../crates/core/src/places/layout.rs)

## What it does

> Placing the rows (08a, "Placing the rows", "The extra space next to the
> frame") and the order in a row (08a, "The order in a row").

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/places/layout.rs:10`](../../../../../crates/core/src/places/layout.rs#L10)
- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/layout.rs:4`](../../../../../crates/core/src/places/layout.rs#L4)
- [module `ikarita-core::places::rows`](rows.md) · approximate · `use` line, path in the code · [`crates/core/src/places/layout.rs:5`](../../../../../crates/core/src/places/layout.rs#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-core::places::aspect`](aspect.md) · approximate · `use` line · [`crates/core/src/places/aspect.rs:10`](../../../../../crates/core/src/places/aspect.rs#L10)
- [module `ikarita-core::places::frame`](frame.md) · approximate · `use` line · [`crates/core/src/places/frame.rs:5`](../../../../../crates/core/src/places/frame.rs#L5)
- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:6`](../../../../../crates/core/src/places/output.rs#L6)
- [module `ikarita-core::places::path`](path.md) · approximate · `use` line · [`crates/core/src/places/path.rs:8`](../../../../../crates/core/src/places/path.rs#L8)
- [module `ikarita-core::places::routes`](routes.md) · approximate · `use` line · [`crates/core/src/places/routes.rs:10`](../../../../../crates/core/src/places/routes.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__aspect["module aspect"]
  crate__ikarita_core__places__frame["module frame"]
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]:::this
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__path["module path"]
  crate__ikarita_core__places__routes["module routes"]
  crate__ikarita_core__places__rows["module rows"]
  crate__ikarita_core__places__aspect -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__frame -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__layout -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__layout -.-> crate__ikarita_core__places__items
  crate__ikarita_core__places__layout -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
