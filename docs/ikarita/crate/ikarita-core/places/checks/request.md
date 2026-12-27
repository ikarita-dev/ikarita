---
type: Part
title: "module ikarita-core::places::checks::request"
description: "The rules of the picture of a request that the tests check (33b, \"The tests\"): each part is in the frame of its folder and in no other, no line crosses a box or a row, and no word is on a line, a box or a word."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::places`](../../places.md) › [module `ikarita-core::places::checks`](../checks.md) › module `ikarita-core::places::checks::request`

# module `ikarita-core::places::checks::request`

- Kind: module
- Code: [`crates/core/src/places/checks/request.rs`](../../../../../../crates/core/src/places/checks/request.rs)

## What it does

> The rules of the picture of a request that the tests check (33b, "The
> tests"): each part is in the frame of its folder and in no other, no
> line crosses a box or a row, and no word is on a line, a box or a word.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · path in the code · [`crates/core/src/places/checks/request.rs:330`](../../../../../../crates/core/src/places/checks/request.rs#L330)
- [module `ikarita-core::levels`](../../levels.md) · approximate · `use` line · [`crates/core/src/places/checks/request.rs:7`](../../../../../../crates/core/src/places/checks/request.rs#L7)
- [module `ikarita-core::places::checks::groups`](groups.md) · approximate · `use` line, path in the code · [`crates/core/src/places/checks/request.rs:6`](../../../../../../crates/core/src/places/checks/request.rs#L6)
- [module `ikarita-core::request`](../../request.md) · approximate · `use` line, path in the code · [`crates/core/src/places/checks/request.rs:8`](../../../../../../crates/core/src/places/checks/request.rs#L8)

## Used by

- [module `ikarita-core::places::checks::groups`](groups.md) · approximate · `use` line · [`crates/core/src/places/checks/groups.rs:6`](../../../../../../crates/core/src/places/checks/groups.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places__checks__groups["module groups"]
  crate__ikarita_core__places__checks__request["module request"]:::this
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__places__checks__groups -.-> crate__ikarita_core__places__checks__request
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_model
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__levels
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__places__checks__groups
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
