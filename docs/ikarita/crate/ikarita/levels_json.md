---
type: Part
title: "module ikarita::levels_json"
description: "The JSON form of the levels (07b, \"The lines of a level\", \"The data of a level for the views\"): the names of the keys of 07b, in the form of the map data (02c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::levels_json`

# module `ikarita::levels_json`

- Kind: module
- Code: [`src/levels_json.rs`](../../../../src/levels_json.rs)

## What it does

> The JSON form of the levels (07b, "The lines of a level", "The data of
> a level for the views"): the names of the keys of 07b, in the form of
> the map data (02c). A snapshot holds them (14a): a line has no ends of
> its own, its direct relation is its index in `now.relations`, and it
> has no list of the relations behind it, which the page never reads
> (D162).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/levels_json.rs:10`](../../../../src/levels_json.rs#L10)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/levels_json.rs:11`](../../../../src/levels_json.rs#L11)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · 1 relation of a part inside · [`src/snapshot/levels.rs:11`](../../../../src/snapshot/levels.rs#L11)

Indirect: 24 more parts, through the parts above.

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
