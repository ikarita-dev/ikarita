---
type: Part
title: "module ikarita::snapshot::levels"
description: "Calculates the places of each level and gives them to the page: the picture of now, the one of the view Change and the ones with each helper."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::snapshot`](../snapshot.md) › module `ikarita::snapshot::levels`

# module `ikarita::snapshot::levels`

- Kind: module
- Code: [`src/snapshot/levels.rs`](../../../../../src/snapshot/levels.rs)

## What it does

The description file:

> Calculates the places of each level and gives them to the page: the picture of now, the one of the view Change and the ones with each helper.

Written by claude-code/claude-opus-5-6 on 2026-12-28, for commit 0b9ac8f. The code changed after this text.

The doc comment:

> The levels of a snapshot with their places (14a), and the picture that only the view Change draws (33a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/snapshot/levels.rs:7`](../../../../../src/snapshot/levels.rs#L7)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/snapshot/levels.rs:8`](../../../../../src/snapshot/levels.rs#L8)
- [module `ikarita::snapshot::pictures`](pictures.md) · approximate · `use` line, path in the code · [`src/snapshot/levels.rs:11`](../../../../../src/snapshot/levels.rs#L11)
- [module `ikarita::snapshot::places_of_now`](places_of_now.md) · approximate · `use` line · [`src/snapshot/levels.rs:12`](../../../../../src/snapshot/levels.rs#L12)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__snapshot__levels["module levels"]:::this
  crate__ikarita__snapshot__pictures["module pictures"]
  crate__ikarita__snapshot__places_Uof_Unow["module places_of_now"]
  crate__ikarita__snapshot__levels -.-> crate__ikarita_core
  crate__ikarita__snapshot__levels -.-> crate__ikarita_model
  crate__ikarita__snapshot__levels -.-> crate__ikarita__snapshot__pictures
  crate__ikarita__snapshot__levels -.-> crate__ikarita__snapshot__places_Uof_Unow
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
