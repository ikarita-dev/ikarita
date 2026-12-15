---
type: Part
title: "module ikarita-core::places::checks::route"
description: "The path of a line, read back from its text, and the exact test of each of its parts against the area of a box (08b, \"Tests\", check 3): a straight part is clipped to the box, and a curve is split until each piece is clearly outside, clearly inside, or a straight piece shorter than `FINE`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::places`](../../places.md) › [module `ikarita-core::places::checks`](../checks.md) › module `ikarita-core::places::checks::route`

# module `ikarita-core::places::checks::route`

- Kind: module
- Code: [`crates/core/src/places/checks/route.rs`](../../../../../../crates/core/src/places/checks/route.rs)

## What it does

> The path of a line, read back from its text, and the exact test of
> each of its parts against the area of a box (08b, "Tests", check 3):
> a straight part is clipped to the box, and a curve is split until each
> piece is clearly outside, clearly inside, or a straight piece shorter
> than `FINE`. No part is tested at samples, so no box between two
> samples is missed.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-core::places::checks::words`](words.md) · approximate · `use` line · [`crates/core/src/places/checks/words.rs:8`](../../../../../../crates/core/src/places/checks/words.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places__checks__route["module route"]:::this
  crate__ikarita_core__places__checks__words["module words"]
  crate__ikarita_core__places__checks__words -.-> crate__ikarita_core__places__checks__route
  classDef this stroke-width:3px
```
