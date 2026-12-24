---
type: Part
title: "module ikarita-core::places::aspect"
description: "The width of the rows of a picture of the page (20b, \"The fit in the window\"; D265)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::aspect`

# module `ikarita-core::places::aspect`

- Kind: module
- Code: [`crates/core/src/places/aspect.rs`](../../../../../crates/core/src/places/aspect.rs)

## What it does

> The width of the rows of a picture of the page (20b, "The fit in the
> window"; D265). A picture of the page with 40 boxes or fewer gets the
> rows of at most 1 to 12 boxes that show it largest in a stage of
> 1200 × 800, not always rows of 6: a frame of 11 parts in rows of 6 is
> twice as wide as high, and a window of 3 to 2 showed it at 76 %. The
> core does not know the window (D92), so the stage is fixed. A picture of the
> committed map keeps the rows of 08a (09b).

## Entry points and pages

None.

## Uses

- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/aspect.rs:9`](../../../../../crates/core/src/places/aspect.rs#L9)
- [module `ikarita-core::places::layout`](layout.md) · approximate · `use` line · [`crates/core/src/places/aspect.rs:10`](../../../../../crates/core/src/places/aspect.rs#L10)
- [module `ikarita-core::places::rows`](rows.md) · approximate · `use` line · [`crates/core/src/places/aspect.rs:11`](../../../../../crates/core/src/places/aspect.rs#L11)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-core::places::quiet`](quiet.md) · approximate · `use` line · [`crates/core/src/places/quiet.rs:5`](../../../../../crates/core/src/places/quiet.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places__aspect["module aspect"]:::this
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]
  crate__ikarita_core__places__quiet["module quiet"]
  crate__ikarita_core__places__rows["module rows"]
  crate__ikarita_core__places__aspect -.-> crate__ikarita_core__places__items
  crate__ikarita_core__places__aspect -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__aspect -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__quiet -.-> crate__ikarita_core__places__aspect
  classDef this stroke-width:3px
```
