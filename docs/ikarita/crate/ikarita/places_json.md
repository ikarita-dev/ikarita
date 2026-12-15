---
type: Part
title: "module ikarita::places_json"
description: "The JSON form of the places (08a, \"The output\"; 08b, \"The text form\"): the names of the keys of 08a, in the form of the map data (02c), and each number in the text form of 08b."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::places_json`

# module `ikarita::places_json`

- Kind: module
- Code: [`src/places_json.rs`](../../../../src/places_json.rs)

## What it does

> The JSON form of the places (08a, "The output"; 08b, "The text form"):
> the names of the keys of 08a, in the form of the map data (02c), and
> each number in the text form of 08b. The tests compare it with
> `expected/places.json` (03b); a snapshot holds it without the keys that
> the page never reads (14a, D162).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/places_json.rs:9`](../../../../src/places_json.rs#L9)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/places_json.rs:10`](../../../../src/places_json.rs#L10)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:14`](../../../../src/snapshot.rs#L14)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__places_Ujson["module places_json"]:::this
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__places_Ujson -.-> crate__ikarita_core
  crate__ikarita__places_Ujson -.-> crate__ikarita_model
  crate__ikarita__snapshot -.-> crate__ikarita__places_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
