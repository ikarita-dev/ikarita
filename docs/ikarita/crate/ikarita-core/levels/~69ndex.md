---
type: Part
title: "module ikarita-core::levels::index"
description: "The tree of the parts of one map, by number: the parent, the children and the chain of each part."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::levels`](../levels.md) › module `ikarita-core::levels::index`

# module `ikarita-core::levels::index`

- Kind: module
- Code: [`crates/core/src/levels/index.rs`](../../../../../crates/core/src/levels/index.rs)

## What it does

> The tree of the parts of one map, by number: the parent, the children
> and the chain of each part. The parts of the map data are sorted by
> stable name (02c), so the order of the numbers is the byte order of the
> stable names.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/levels/index.rs:8`](../../../../../crates/core/src/levels/index.rs#L8)

## Used by

- [module `ikarita-core::levels::lines`](lines.md) · approximate · `use` line · [`crates/core/src/levels/lines.rs:12`](../../../../../crates/core/src/levels/lines.rs#L12)
- [module `ikarita-core::levels::one_map`](one_map.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/one_map.rs:8`](../../../../../crates/core/src/levels/one_map.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels___T69ndex["module index"]:::this
  crate__ikarita_core__levels__lines["module lines"]
  crate__ikarita_core__levels__one_Umap["module one_map"]
  crate__ikarita_core__levels___T69ndex -.-> crate__ikarita_model
  crate__ikarita_core__levels__lines -.-> crate__ikarita_core__levels___T69ndex
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels___T69ndex
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
