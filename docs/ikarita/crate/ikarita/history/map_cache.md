---
type: Part
title: "module ikarita::history::map_cache"
description: "The cache of the map of a commit (13a, \"The cache\"): `<common>/<name>/cache/<tool version>/<commit>.json`, read only when it is valid and of this version, written with a rename, at most 50 files."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita`](../../ikarita.md) › [module `ikarita::history`](../history.md) › module `ikarita::history::map_cache`

# module `ikarita::history::map_cache`

- Kind: module
- Code: [`src/history/map_cache.rs`](../../../../../src/history/map_cache.rs)

## What it does

> The cache of the map of a commit (13a, "The cache"):
> `<common>/<name>/cache/<tool version>/<commit>.json`, read only when it
> is valid and of this version, written with a rename, at most 50 files.

## Entry points and pages

None.

## Uses

- [crate `ikarita-core`](../../ikarita-core.md) · approximate · `use` line · [`src/history/map_cache.rs:9`](../../../../../src/history/map_cache.rs#L9)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`src/history/map_cache.rs:10`](../../../../../src/history/map_cache.rs#L10)
- [module `ikarita::history::kept`](kept.md) · approximate · `use` line, path in the code · [`src/history/map_cache.rs:13`](../../../../../src/history/map_cache.rs#L13)
- [module `ikarita::history::looks`](looks.md) · approximate · `use` line · [`src/history/map_cache.rs:14`](../../../../../src/history/map_cache.rs#L14)
- [module `ikarita::history::old_map`](old_map.md) · approximate · `use` line · [`src/history/map_cache.rs:15`](../../../../../src/history/map_cache.rs#L15)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita::history::ages`](ages.md) · approximate · 1 relation of a part inside · [`src/history/ages/cache.rs:16`](../../../../../src/history/ages/cache.rs#L16)
- [module `ikarita::history::old_map`](old_map.md) · approximate · `use` line, path in the code · [`src/history/old_map.rs:16`](../../../../../src/history/old_map.rs#L16)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core("crate ikarita-core · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita__history__ages["module ages"]
  crate__ikarita__history__kept["module kept"]
  crate__ikarita__history__looks["module looks"]
  crate__ikarita__history__map_Ucache["module map_cache"]:::this
  crate__ikarita__history__old_Umap["module old_map"]
  crate__ikarita__history__ages -.-> crate__ikarita__history__map_Ucache
  crate__ikarita__history__map_Ucache -.-> crate__ikarita_core
  crate__ikarita__history__map_Ucache -.-> crate__ikarita_model
  crate__ikarita__history__map_Ucache -.-> crate__ikarita__history__kept
  crate__ikarita__history__map_Ucache -.-> crate__ikarita__history__looks
  crate__ikarita__history__map_Ucache -.-> crate__ikarita__history__old_Umap
  crate__ikarita__history__old_Umap -.-> crate__ikarita__history__map_Ucache
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
