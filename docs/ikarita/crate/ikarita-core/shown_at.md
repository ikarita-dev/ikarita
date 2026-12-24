---
type: Part
title: "module ikarita-core::shown_at"
description: "Where the website shows a content folder (28a, \"Where the content is shown\"; D508): the pages and the REST routes that the relations of the map reach from the parts that read the folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::shown_at`

# module `ikarita-core::shown_at`

- Kind: module
- Code: [`crates/core/src/shown_at.rs`](../../../../crates/core/src/shown_at.rs)

## What it does

> Where the website shows a content folder (28a, "Where the content is shown"; D508): the pages and the REST routes that the relations of the map reach from the parts that read the folder.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/shown_at.rs:5`](../../../../crates/core/src/shown_at.rs#L5)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:30`](../../../../crates/core/src/build.rs#L30)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__shown_Uat["module shown_at"]:::this
  crate__ikarita_core__build -.-> crate__ikarita_core__shown_Uat
  crate__ikarita_core__shown_Uat -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
