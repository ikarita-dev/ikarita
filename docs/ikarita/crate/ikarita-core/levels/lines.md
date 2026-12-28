---
type: Part
title: "module ikarita-core::levels::lines"
description: "The lines of each level of one map (07b, \"How a relation shows on a level\", D50), and the boxes that they need."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::levels`](../levels.md) › module `ikarita-core::levels::lines`

# module `ikarita-core::levels::lines`

- Kind: module
- Code: [`crates/core/src/levels/lines.rs`](../../../../../crates/core/src/levels/lines.rs)

## What it does

> The lines of each level of one map (07b, "How a relation shows on a
> level", D50), and the boxes that they need.
>
> A relation shows only on level 1 and on the levels of the parts that
> contain one of its ends, so each relation is visited one time, with
> the chains of its two ends: the work grows with the relations times
> the depth of the tree, not with the number of levels.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/levels/lines.rs:11`](../../../../../crates/core/src/levels/lines.rs#L11)
- [module `ikarita-core::levels::index`](~69ndex.md) · approximate · `use` line · [`crates/core/src/levels/lines.rs:14`](../../../../../crates/core/src/levels/lines.rs#L14)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-core::levels::one_map`](one_map.md) · approximate · `use` line · [`crates/core/src/levels/one_map.rs:10`](../../../../../crates/core/src/levels/one_map.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels___T69ndex["module index"]
  crate__ikarita_core__levels__lines["module lines"]:::this
  crate__ikarita_core__levels__one_Umap["module one_map"]
  crate__ikarita_core__levels__lines -.-> crate__ikarita_model
  crate__ikarita_core__levels__lines -.-> crate__ikarita_core__levels___T69ndex
  crate__ikarita_core__levels__one_Umap -.-> crate__ikarita_core__levels__lines
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
