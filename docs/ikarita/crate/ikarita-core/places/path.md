---
type: Part
title: "module ikarita-core::places::path"
description: "The ports of the lines on the boxes and the path of each line (08b, \"The ports\", \"The path\", \"To the next box\", \"To a further box\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::path`

# module `ikarita-core::places::path`

- Kind: module
- Code: [`crates/core/src/places/path.rs`](../../../../../crates/core/src/places/path.rs)

## What it does

> The ports of the lines on the boxes and the path of each line (08b,
> "The ports", "The path", "To the next box", "To a further box").

## Entry points and pages

None.

## Uses

- [module `ikarita-core::places::items`](items.md) · approximate · `use` line · [`crates/core/src/places/path.rs:7`](../../../../../crates/core/src/places/path.rs#L7)
- [module `ikarita-core::places::layout`](layout.md) · approximate · `use` line · [`crates/core/src/places/path.rs:8`](../../../../../crates/core/src/places/path.rs#L8)
- [module `ikarita-core::places::routes`](routes.md) · approximate · `use` line, path in the code · [`crates/core/src/places/path.rs:9`](../../../../../crates/core/src/places/path.rs#L9)
- [module `ikarita-core::places::rows`](rows.md) · approximate · `use` line · [`crates/core/src/places/path.rs:10`](../../../../../crates/core/src/places/path.rs#L10)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:8`](../../../../../crates/core/src/places/output.rs#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places__items["module items"]
  crate__ikarita_core__places__layout["module layout"]
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__path["module path"]:::this
  crate__ikarita_core__places__routes["module routes"]
  crate__ikarita_core__places__rows["module rows"]
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__path
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__items
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__layout
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__routes
  crate__ikarita_core__places__path -.-> crate__ikarita_core__places__rows
  classDef this stroke-width:3px
```
