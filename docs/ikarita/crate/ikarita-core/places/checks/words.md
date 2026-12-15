---
type: Part
title: "module ikarita-core::places::checks::words"
description: "The rule of the words of a mark (12b, \"Where a line meets a box\"; 12c, \"A mark on a box\"): no line ends under, or passes under, the word of a mark or the word `description not updated` of any box, in any view, so each arrow head is seen whole."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::places`](../../places.md) › [module `ikarita-core::places::checks`](../checks.md) › module `ikarita-core::places::checks::words`

# module `ikarita-core::places::checks::words`

- Kind: module
- Code: [`crates/core/src/places/checks/words.rs`](../../../../../../crates/core/src/places/checks/words.rs)

## What it does

> The rule of the words of a mark (12b, "Where a line meets a box"; 12c,
> "A mark on a box"): no line ends under, or passes under, the word of a
> mark or the word `description not updated` of any box, in any view, so
> each arrow head is seen whole. The zones are the places of the words
> that 12c gives, with the widest word that each zone can hold.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/places/checks/words.rs:9`](../../../../../../crates/core/src/places/checks/words.rs#L9)
- [module `ikarita-core::places::checks::route`](route.md) · approximate · `use` line · [`crates/core/src/places/checks/words.rs:8`](../../../../../../crates/core/src/places/checks/words.rs#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__checks__route["module route"]
  crate__ikarita_core__places__checks__words["module words"]:::this
  crate__ikarita_core__places__checks__words -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__checks__words -.-> crate__ikarita_core__places__checks__route
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
