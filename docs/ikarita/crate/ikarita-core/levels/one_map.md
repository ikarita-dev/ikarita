---
type: Part
title: "module ikarita-core::levels::one_map"
description: "The levels of one map, and one level of now with the compared map (07b, \"With a compared map\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::levels`](../levels.md) › module `ikarita-core::levels::one_map`

# module `ikarita-core::levels::one_map`

- Kind: module
- Code: [`crates/core/src/levels/one_map.rs`](../../../../../crates/core/src/levels/one_map.rs)

## What it does

> The levels of one map, and one level of now with the compared map
> (07b, "With a compared map").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/levels/one_map.rs:6`](../../../../../crates/core/src/levels/one_map.rs#L6)
- [module `ikarita-core::flow`](../flow.md) · approximate · `use` line · [`crates/core/src/levels/one_map.rs:12`](../../../../../crates/core/src/levels/one_map.rs#L12)
- [module `ikarita-core::levels::folders`](folders.md) · approximate · `use` line · [`crates/core/src/levels/one_map.rs:8`](../../../../../crates/core/src/levels/one_map.rs#L8)
- [module `ikarita-core::levels::index`](~69ndex.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/one_map.rs:9`](../../../../../crates/core/src/levels/one_map.rs#L9)
- [module `ikarita-core::levels::lines`](lines.md) · approximate · `use` line · [`crates/core/src/levels/one_map.rs:10`](../../../../../crates/core/src/levels/one_map.rs#L10)

## Used by

- [module `ikarita-core::levels::beside`](beside.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/beside.rs:9`](../../../../../crates/core/src/levels/beside.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__levels__beside["module beside"]
  crate__ikarita_core__levels__folders["module folders"]
  crate__ikarita_core__levels___T69ndex["module index"]
  crate__ikarita_core__levels__lines["module lines"]
  crate__ikarita_core__levels__one_Umap["module one_map"]:::this
  crate__ikarita_core__levels__beside -.-> crate__ikarita_core__levels__one_Umap
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_model
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__flow
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels___T69ndex
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
