---
type: Part
title: "module ikarita-core::places::checks"
description: "The rules that the tests check on the places of a level (08b, \"Tests\", checks 2 to 5, and the rule of the words of a mark of 12b)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::places`](../places.md) › module `ikarita-core::places::checks`

# module `ikarita-core::places::checks`

- Kind: module
- Code: [`crates/core/src/places/checks.rs`](../../../../../crates/core/src/places/checks.rs)

## What it does

> The rules that the tests check on the places of a level (08b, "Tests",
> checks 2 to 5, and the rule of the words of a mark of 12b). Only the
> tests use this module.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 2 relations of parts inside · [`crates/core/src/places/checks/groups.rs:4`](../../../../../crates/core/src/places/checks/groups.rs#L4)
- [module `ikarita-core::levels`](../levels.md) · approximate · 2 relations of parts inside · [`crates/core/src/places/checks/request.rs:7`](../../../../../crates/core/src/places/checks/request.rs#L7)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/places/checks.rs:15`](../../../../../crates/core/src/places/checks.rs#L15)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__checks["module checks"]:::this
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__places__checks -.-> crate__ikarita_model
  crate__ikarita_core__places__checks -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__checks -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 3 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  subgraph crate__ikarita_core__places__checks ["module checks"]
    crate__ikarita_core__places__checks__groups["module groups"]
    crate__ikarita_core__places__checks__request["module request"]
    crate__ikarita_core__places__checks__route["module route"]
    crate__ikarita_core__places__checks__words["module words"]
  end
  crate__ikarita_core__places__checks__groups -.-> crate__ikarita_model
  crate__ikarita_core__places__checks__groups -.-> crate__ikarita_core__places__checks__request
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_model
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__places__checks__groups
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__request
  crate__ikarita_core__places__checks__words -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__checks__words -.-> crate__ikarita_core__places__checks__route
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::places::checks::groups`](checks/groups.md) · The rule of the quiet frames of the first picture of a repository (33j): each one is around its rows, and on no other box. · uses 2, used by 1
- [module `ikarita-core::places::checks::words`](checks/words.md) · The rule of the words of a mark (12b, "Where a line meets a box"; 12c, "A mark on a box"): no line ends under, or passes under, the word of a mark or the word `description not updated` of any box, in any view, so each arrow head is seen whole. · uses 2, used by 0

### Row 2

- [module `ikarita-core::places::checks::request`](checks/request.md) · The rules of the picture of a request that the tests check (33b, "The tests"): each part is in the frame of its folder and in no other, no line crosses a box or a row, and no word is on a line, a box or a word. · uses 4, used by 1
- [module `ikarita-core::places::checks::route`](checks/route.md) · The path of a line, read back from its text, and the exact test of each of its parts against the area of a box (08b, "Tests", check 3): a straight part is clipped to the box, and a curve is split until each piece is clearly outside, clearly inside, or a straight piece shorter than `FINE`. · uses 0, used by 1
