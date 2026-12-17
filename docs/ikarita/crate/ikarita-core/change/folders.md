---
type: Part
title: "module ikarita-core::change::folders"
description: "The marks of the folders (20a, \"The change view\", D254): a folder is `new` when each part of level 1 that it holds is new, else `changed` when one part that it holds has a mark; never removed."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::change`](../change.md) › module `ikarita-core::change::folders`

# module `ikarita-core::change::folders`

- Kind: module
- Code: [`crates/core/src/change/folders.rs`](../../../../../crates/core/src/change/folders.rs)

## What it does

> The marks of the folders (20a, "The change view", D254): a folder is
> `new` when each part of level 1 that it holds is new, else `changed`
> when one part that it holds has a mark; never removed. The inside
> counts give the number of the parts of level 1 that it holds, by mark.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/change/folders.rs:8`](../../../../../crates/core/src/change/folders.rs#L8)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/change/folders.rs:11`](../../../../../crates/core/src/change/folders.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__change__folders["module folders"]:::this
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__change__folders -.-> crate__ikarita_model
  crate__ikarita_core__change__folders -.-> crate__ikarita_core__levels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
