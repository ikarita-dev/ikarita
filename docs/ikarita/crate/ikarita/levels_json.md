---
type: Part
title: "module ikarita::levels_json"
description: "The JSON form of the levels and of the neighbours (07b, \"The lines of a level\", \"The data of a level for the views\", \"The neighbours of a part\"): the names of the keys of 07b, in the form of the map data (02c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::levels_json`

# module `ikarita::levels_json`

- Kind: module
- Code: [`src/levels_json.rs`](../../../../src/levels_json.rs)

## What it does

> The JSON form of the levels and of the neighbours (07b, "The lines of
> a level", "The data of a level for the views", "The neighbours of a
> part"): the names of the keys of 07b, in the form of the map data
> (02c). A snapshot holds them (14a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/levels_json.rs:8`](../../../../src/levels_json.rs#L8)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/levels_json.rs:9`](../../../../src/levels_json.rs#L9)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:15`](../../../../src/snapshot.rs#L15)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__levels_Ujson["module levels_json"]:::this
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__levels_Ujson -.-> crate__ikarita_core
  crate__ikarita__levels_Ujson -.-> crate__ikarita_model
  crate__ikarita__snapshot -.-> crate__ikarita__levels_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
