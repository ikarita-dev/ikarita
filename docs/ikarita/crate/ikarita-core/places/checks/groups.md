---
type: Part
title: "module ikarita-core::places::checks::groups"
description: "The rule of the quiet frames of the first picture of a repository (33j): each one is around its rows, and on no other box."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::places`](../../places.md) › [module `ikarita-core::places::checks`](../checks.md) › module `ikarita-core::places::checks::groups`

# module `ikarita-core::places::checks::groups`

- Kind: module
- Code: [`crates/core/src/places/checks/groups.rs`](../../../../../../crates/core/src/places/checks/groups.rs)

## What it does

> The rule of the quiet frames of the first picture of a repository (33j):
> each one is around its rows, and on no other box.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/places/checks/groups.rs:4`](../../../../../../crates/core/src/places/checks/groups.rs#L4)
- [module `ikarita-core::places::checks::request`](request.md) · approximate · `use` line · [`crates/core/src/places/checks/groups.rs:8`](../../../../../../crates/core/src/places/checks/groups.rs#L8)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-core::places::checks::request`](request.md) · approximate · `use` line, path in the code · [`crates/core/src/places/checks/request.rs:6`](../../../../../../crates/core/src/places/checks/request.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__places__checks__groups["module groups"]:::this
  crate__ikarita_core__places__checks__request["module request"]
  crate__ikarita_core__places__checks__groups -.-> crate__ikarita_model
  crate__ikarita_core__places__checks__groups -.-> crate__ikarita_core__places__checks__request
  crate__ikarita_core__places__checks__request -.-> crate__ikarita_core__places__checks__groups
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
