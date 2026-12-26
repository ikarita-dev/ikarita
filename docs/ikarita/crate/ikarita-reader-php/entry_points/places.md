---
type: Part
title: "module ikarita-reader-php::entry_points::places"
description: "The place of the method that answers a route, and the page that it shows (31e, 33a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::entry_points`](../entry_points.md) › module `ikarita-reader-php::entry_points::places`

# module `ikarita-reader-php::entry_points::places`

- Kind: module
- Code: [`crates/reader-php/src/entry_points/places.rs`](../../../../../crates/reader-php/src/entry_points/places.rs)

## What it does

> The place of the method that answers a route, and the page that it shows (31e, 33a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points/places.rs:3`](../../../../../crates/reader-php/src/entry_points/places.rs#L3)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line · [`crates/reader-php/src/entry_points/places.rs:5`](../../../../../crates/reader-php/src/entry_points/places.rs#L5)
- [module `ikarita-reader-php::views`](../views.md) · approximate · `use` line · [`crates/reader-php/src/entry_points/places.rs:6`](../../../../../crates/reader-php/src/entry_points/places.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__entry_Upoints__places["module places"]:::this
  crate__ikarita_reader_php__views["module views"]:::outside
  crate__ikarita_reader_php__entry_Upoints__places -.-> crate__ikarita_model
  crate__ikarita_reader_php__entry_Upoints__places -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__entry_Upoints__places -.-> crate__ikarita_reader_php__views
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
