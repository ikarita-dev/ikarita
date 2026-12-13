---
type: Part
title: "module ikarita-core::pages::index"
description: "The index of one level for its pages: each line by its pair, the lines of each box, and the outside boxes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::pages`](../pages.md) › module `ikarita-core::pages::index`

# module `ikarita-core::pages::index`

- Kind: module
- Code: [`crates/core/src/pages/index.rs`](../../../../../crates/core/src/pages/index.rs)

## What it does

> The index of one level for its pages: each line by its pair, the
> lines of each box, and the outside boxes. It is made one time, so the
> pages of a level take a time linear in its size.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/pages/index.rs:7`](../../../../../crates/core/src/pages/index.rs#L7)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/pages/index.rs:9`](../../../../../crates/core/src/pages/index.rs#L9)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__pages___T69ndex["module index"]:::this
  crate__ikarita_core__pages___T69ndex -.-> crate__ikarita_model
  crate__ikarita_core__pages___T69ndex -.-> crate__ikarita_core__levels
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
