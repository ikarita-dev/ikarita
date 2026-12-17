---
type: Part
title: "module ikarita-core::places::rows"
description: "The rows of a level (08a, \"The order of the rows\") and the boxes of the change view only in them (08a, \"The boxes of the change view only\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::rows`

# module `ikarita-core::places::rows`

- Kind: module
- Code: [`crates/core/src/places/rows.rs`](../../../../../crates/core/src/places/rows.rs)

## What it does

> The rows of a level (08a, "The order of the rows") and the boxes of the
> change view only in them (08a, "The boxes of the change view only").

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/places/rows.rs:8`](../../../../../crates/core/src/places/rows.rs#L8)
- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/rows.rs:7`](../../../../../crates/core/src/places/rows.rs#L7)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-core::places::aspect`](aspect.md) · approximate · `use` line · [`crates/core/src/places/aspect.rs:11`](../../../../../crates/core/src/places/aspect.rs#L11)
- [module `ikarita-core::places::layout`](layout.md) · approximate · `use` line, path in the code · [`crates/core/src/places/layout.rs:5`](../../../../../crates/core/src/places/layout.rs#L5)
- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:10`](../../../../../crates/core/src/places/output.rs#L10)
- [module `ikarita-core::places::path`](path.md) · approximate · `use` line · [`crates/core/src/places/path.rs:10`](../../../../../crates/core/src/places/path.rs#L10)
- [module `ikarita-core::places::routes`](routes.md) · approximate · `use` line, path in the code · [`crates/core/src/places/routes.rs:11`](../../../../../crates/core/src/places/routes.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__aspect["module aspect"]
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__path["module path"]
  crate__ikarita_core__places__routes["module routes"]
  crate__ikarita_core__places__rows["module rows"]:::this
  crate__ikarita_core__places__aspect -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__layout -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__routes -.-> crate__ikarita_core__places__rows
  crate__ikarita_core__places__rows -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__rows -.-> crate__ikarita_core__places__items
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
