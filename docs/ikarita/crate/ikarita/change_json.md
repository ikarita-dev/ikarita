---
type: Part
title: "module ikarita::change_json"
description: "The JSON form of the change data (07c, \"The data of the change\"): the names of the JSON keys of 07c, in the form of the map data (02c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita`](../ikarita.md) › module `ikarita::change_json`

# module `ikarita::change_json`

- Kind: module
- Code: [`src/change_json.rs`](../../../../src/change_json.rs)

## What it does

> The JSON form of the change data (07c, "The data of the change"): the
> names of the JSON keys of 07c, in the form of the map data (02c). The
> tests compare it with `expected/change.json`. A snapshot holds it with
> the parts and the items in the form of the snapshot (14a, D162).

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../ikarita-core.md) · approximate · `use` line · [`src/change_json.rs:11`](../../../../src/change_json.rs#L11)
- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`src/change_json.rs:13`](../../../../src/change_json.rs#L13)
- [module `ikarita::snapshot_map`](snapshot_map.md) · approximate · `use` line, path in the code · [`src/change_json.rs:15`](../../../../src/change_json.rs#L15)

## Used by

- [module `ikarita::snapshot`](snapshot.md) · approximate · `use` line, path in the code · [`src/snapshot.rs:15`](../../../../src/snapshot.rs#L15)

Indirect: 16 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__change_Ujson["module change_json"]:::this
  crate__ikarita__snapshot["module snapshot"]
  crate__ikarita__snapshot_Umap["module snapshot_map"]
  crate__ikarita__change_Ujson -.-> crate__ikarita_core
  crate__ikarita__change_Ujson -.-> crate__ikarita_model
  crate__ikarita__change_Ujson -.-> crate__ikarita__snapshot_Umap
  crate__ikarita__snapshot -.-> crate__ikarita__change_Ujson
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
