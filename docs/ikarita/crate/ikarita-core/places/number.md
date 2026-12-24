---
type: Part
title: "module ikarita-core::places::number"
description: "The text form of the numbers of the places (08b, \"The text form\"): the rounding to one decimal, the rounding up of the size of the picture, and the text of a rounded value."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::number`

# module `ikarita-core::places::number`

- Kind: module
- Code: [`crates/core/src/places/number.rs`](../../../../../crates/core/src/places/number.rs)

## What it does

> The text form of the numbers of the places (08b, "The text form"):
> the rounding to one decimal, the rounding up of the size of the
> picture, and the text of a rounded value.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::places::output`](output.md) · approximate · `use` line · [`crates/core/src/places/output.rs:7`](../../../../../crates/core/src/places/output.rs#L7)
- [module `ikarita-core::places::quiet`](quiet.md) · approximate · path in the code · [`crates/core/src/places/quiet.rs:176`](../../../../../crates/core/src/places/quiet.rs#L176)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places__number["module number"]:::this
  crate__ikarita_core__places__output["module output"]
  crate__ikarita_core__places__quiet["module quiet"]
  crate__ikarita_core__places__output -.-> crate__ikarita_core__places__number
  crate__ikarita_core__places__quiet -.-> crate__ikarita_core__places__number
  classDef this stroke-width:3px
```
