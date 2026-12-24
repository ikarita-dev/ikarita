---
type: Part
title: "module ikarita-core::request::layout::sizes"
description: "What an item needs: its width, and the order of the boxes in a frame."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::layout`](../layout.md) › module `ikarita-core::request::layout::sizes`

# module `ikarita-core::request::layout::sizes`

- Kind: module
- Code: [`crates/core/src/request/layout/sizes.rs`](../../../../../../crates/core/src/request/layout/sizes.rs)

## What it does

> What an item needs: its width, and the order of the boxes in a frame.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/layout/sizes.rs:3`](../../../../../../crates/core/src/request/layout/sizes.rs#L3)

## Used by

- [module `ikarita-core::request::layout::quiet`](quiet.md) · approximate · `use` line · [`crates/core/src/request/layout/quiet.rs:3`](../../../../../../crates/core/src/request/layout/quiet.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__layout__quiet["module quiet"]
  crate__ikarita_core__request__layout__sizes["module sizes"]:::this
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__request__layout__sizes
  crate__ikarita_core__request__layout__sizes -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
