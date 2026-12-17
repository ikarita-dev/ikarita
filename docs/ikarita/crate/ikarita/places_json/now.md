---
type: Part
title: "module ikarita::places_json::now"
description: "The places of now of a level in a snapshot (14a, \"The levels\"; 08a, \"The places of now\"; D271), in a short form: the page takes each value that it does not hold from the places of the change view."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::places_json`](../places_json.md) › module `ikarita::places_json::now`

# module `ikarita::places_json::now`

- Kind: module
- Code: [`src/places_json/now.rs`](../../../../../src/places_json/now.rs)

## What it does

> The places of now of a level in a snapshot (14a, "The levels"; 08a,
> "The places of now"; D271), in a short form: the page takes each value
> that it does not hold from the places of the change view.
>
> - `height`, `frame`, `head` and `contains`: those of the places of now.
> - `y`: the y of each box of now that has another y, by part.
> - `lines`: the route of each line of now that has another route, by
>   its position in `lines` (14a, "By position").
>
> The page of `example-fleet` stays under its limit (12g, D261): its
> folder `crates/` has 142 lines, and 58 of them change.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/places_json/now.rs:17`](../../../../../src/places_json/now.rs#L17)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/places_json/now.rs:18`](../../../../../src/places_json/now.rs#L18)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__places_Ujson__now["module now"]:::this
  crate__ikarita__places_Ujson__now -.-> crate__ikarita_core
  crate__ikarita__places_Ujson__now -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
