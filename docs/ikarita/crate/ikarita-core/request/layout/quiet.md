---
type: Part
title: "module ikarita-core::request::layout::quiet"
description: "The place of the quiet boxes in the picture of a request (33a, D759)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::layout`](../layout.md) › module `ikarita-core::request::layout::quiet`

# module `ikarita-core::request::layout::quiet`

- Kind: module
- Code: [`crates/core/src/request/layout/quiet.rs`](../../../../../../crates/core/src/request/layout/quiet.rs)

## What it does

> The place of the quiet boxes in the picture of a request (33a, D759).

## Entry points and pages

None.

## Uses

- [module `ikarita-core::places`](../../places.md) · approximate · `use` line, path in the code · [`crates/core/src/request/layout/quiet.rs:5`](../../../../../../crates/core/src/request/layout/quiet.rs#L5)
- [module `ikarita-core::request::layout::sizes`](sizes.md) · approximate · `use` line · [`crates/core/src/request/layout/quiet.rs:3`](../../../../../../crates/core/src/request/layout/quiet.rs#L3)
- [module `ikarita-core::tree`](../../tree.md) · approximate · `use` line · [`crates/core/src/request/layout/quiet.rs:6`](../../../../../../crates/core/src/request/layout/quiet.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__layout__quiet["module quiet"]:::this
  crate__ikarita_core__request__layout__sizes["module sizes"]
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__places
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__request__layout__sizes
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__tree
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
