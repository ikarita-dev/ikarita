---
type: Part
title: "module ikarita-core::places::quiet"
description: "The quiet boxes of the top folders that have no part in the picture (33a, D759): one block at the right in the frame, where no line passes, in the order of the list \"Parts\", from the top of each column."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::quiet`

# module `ikarita-core::places::quiet`

- Kind: module
- Code: [`crates/core/src/places/quiet.rs`](../../../../../crates/core/src/places/quiet.rs)

## What it does

> The quiet boxes of the top folders that have no part in the picture
> (33a, D759): one block at the right in the frame, where no line passes,
> in the order of the list "Parts", from the top of each column.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/places/quiet.rs:7`](../../../../../crates/core/src/places/quiet.rs#L7)
- [module `ikarita-core::places::aspect`](aspect.md) · approximate · `use` line · [`crates/core/src/places/quiet.rs:5`](../../../../../crates/core/src/places/quiet.rs#L5)
- [module `ikarita-core::places::number`](number.md) · approximate · path in the code · [`crates/core/src/places/quiet.rs:213`](../../../../../crates/core/src/places/quiet.rs#L213)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line · [`crates/core/src/places/quiet.rs:8`](../../../../../crates/core/src/places/quiet.rs#L8)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__aspect["module aspect"]
  crate__ikarita_core__places__number["module number"]
  crate__ikarita_core__places__quiet["module quiet"]:::this
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__places__quiet -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__quiet -.-> crate__ikarita_core__places__aspect
  crate__ikarita_core__places__quiet -.-> crate__ikarita_core__places__number
  crate__ikarita_core__places__quiet -.-> crate__ikarita_core__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
