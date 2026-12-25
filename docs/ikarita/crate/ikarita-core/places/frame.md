---
type: Part
title: "module ikarita-core::places::frame"
description: "The frame and the box of the open part (08a, \"The frame and the box of the open part\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::frame`

# module `ikarita-core::places::frame`

- Kind: module
- Code: [`crates/core/src/places/frame.rs`](../../../../../crates/core/src/places/frame.rs)

## What it does

> The frame and the box of the open part (08a, "The frame and the box of
> the open part").

## Entry points and pages

None.

## Uses

- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/frame.rs:4`](../../../../../crates/core/src/places/frame.rs#L4)
- [module `ikarita-core::places::layout`](layout.md) · approximate · `use` line · [`crates/core/src/places/frame.rs:5`](../../../../../crates/core/src/places/frame.rs#L5)
- [module `ikarita-core::places::rows`](rows.md) · approximate · `use` line · [`crates/core/src/places/frame.rs:6`](../../../../../crates/core/src/places/frame.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-core::places::now`](now.md) · approximate · `use` line, path in the code · [`crates/core/src/places/now.rs:17`](../../../../../crates/core/src/places/now.rs#L17)
- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:4`](../../../../../crates/core/src/places/output.rs#L4)
- [module `ikarita-core::places::routes`](routes.md) · approximate · `use` line, path in the code · [`crates/core/src/places/routes.rs:8`](../../../../../crates/core/src/places/routes.rs#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places__frame["module frame"]:::this
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]
  crate__ikarita_core__places__now["module now"]
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__routes["module routes"]
  crate__ikarita_core__places__rows["module rows"]
  crate__ikarita_core__places__frame -.-> crate__ikarita_core__places__items
  crate__ikarita_core__places__frame -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__frame -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__now -.-> crate__ikarita_core__places__frame
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__frame
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__frame
  classDef this stroke-width:3px
```
