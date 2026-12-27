---
type: Part
title: "module ikarita::places_json::request"
description: "The keys of the picture of a request (33a, 33b) in the JSON form of the places."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::places_json`](../places_json.md) › module `ikarita::places_json::request`

# module `ikarita::places_json::request`

- Kind: module
- Code: [`src/places_json/request.rs`](../../../../../src/places_json/request.rs)

## What it does

> The keys of the picture of a request (33a, 33b) in the JSON form of the
> places. Each one is optional: the data of each other level does not
> grow.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line, path in the code · [`src/places_json/request.rs:8`](../../../../../src/places_json/request.rs#L8)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/places_json/request.rs:10`](../../../../../src/places_json/request.rs#L10)

## Used by

- [module `ikarita::snapshot`](../snapshot.md) · approximate · 1 relation of a part inside · [`src/snapshot/pictures.rs:11`](../../../../../src/snapshot/pictures.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__places_Ujson__request["module request"]:::this
  crate__ikarita__snapshot["module snapshot"]:::outside
  crate__ikarita__places_Ujson__request -.-> crate__ikarita_core
  crate__ikarita__places_Ujson__request -.-> crate__ikarita_model
  crate__ikarita__snapshot -.-> crate__ikarita__places_Ujson__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
