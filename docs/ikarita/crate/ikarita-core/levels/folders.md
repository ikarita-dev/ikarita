---
type: Part
title: "module ikarita-core::levels::folders"
description: "The folders of the map (20a, \"Which folders become a box\", D250, D251): the folders of the repository that hold two or more Apps or folder boxes, their holders, their items and their names `dir:<path>`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::levels`](../levels.md) › module `ikarita-core::levels::folders`

# module `ikarita-core::levels::folders`

- Kind: module
- Code: [`crates/core/src/levels/folders.rs`](../../../../../crates/core/src/levels/folders.rs)

## What it does

> The folders of the map (20a, "Which folders become a box", D250,
> D251): the folders of the repository that hold two or more Apps or
> folder boxes, their holders, their items and their names `dir:<path>`.
> A folder is not a part: the map data does not change.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/folders.rs:8`](../../../../../crates/core/src/levels/folders.rs#L8)

## Used by

- [module `ikarita-core::change`](../change.md) · approximate · `use` line, path in the code · [`crates/core/src/change.rs:17`](../../../../../crates/core/src/change.rs#L17)
- [module `ikarita-core::levels::index`](~69ndex.md) · approximate · `use` line · [`crates/core/src/levels/index.rs:12`](../../../../../crates/core/src/levels/index.rs#L12)
- [module `ikarita-core::levels::one_map`](one_map.md) · approximate · `use` line · [`crates/core/src/levels/one_map.rs:8`](../../../../../crates/core/src/levels/one_map.rs#L8)
- [module `ikarita-core::levels::texts`](texts.md) · approximate · `use` line · [`crates/core/src/levels/texts.rs:7`](../../../../../crates/core/src/levels/texts.rs#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__change["module change"]:::outside
  crate__ikarita_core__levels__folders["module folders"]:::this
  crate__ikarita_core__levels___T69ndex["module index"]
  crate__ikarita_core__levels__one_Umap["module one_map"]
  crate__ikarita_core__levels__texts["module texts"]
  crate__ikarita_core__change -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__folders -.-> crate__ikarita_model
  crate__ikarita_core__levels___T69ndex -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels__folders
  crate__ikarita_core__levels__texts -.-> crate__ikarita_core__levels__folders
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
