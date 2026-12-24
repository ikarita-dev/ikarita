---
type: Part
title: "module ikarita-core::request::layout"
description: "The places of the frames and the boxes of an App (33b, \"The core\"): the columns from the way in to the pages, the rows of each column, and what is inside each frame."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::layout`

# module `ikarita-core::request::layout`

- Kind: module
- Code: [`crates/core/src/request/layout.rs`](../../../../../crates/core/src/request/layout.rs)

## What it does

> The places of the frames and the boxes of an App (33b, "The core"): the
> columns from the way in to the pages, the rows of each column, and what
> is inside each frame.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/core/src/request/layout.rs:5`](../../../../../crates/core/src/request/layout.rs#L5)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line, path in the code · [`crates/core/src/request/layout.rs:9`](../../../../../crates/core/src/request/layout.rs#L9)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line, path in the code · [`crates/core/src/request/layout.rs:7`](../../../../../crates/core/src/request/layout.rs#L7)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line · [`crates/core/src/request/layout.rs:10`](../../../../../crates/core/src/request/layout.rs#L10)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code · [`crates/core/src/request/drawing.rs:8`](../../../../../crates/core/src/request/drawing.rs#L8)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:10`](../../../../../crates/core/src/request/level.rs#L10)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__layout["module layout"]:::this
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__layout -.-> crate__ikarita_model
  crate__ikarita_core__request__layout -.-> crate__ikarita_core__places
  crate__ikarita_core__request__layout -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__layout -.-> crate__ikarita_core__tree
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_core__request__layout ["module layout"]
    crate__ikarita_core__request__layout__sizes["module sizes"]
  end
  crate__ikarita_core__request__layout__sizes -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::request::layout::sizes`](layout/sizes.md) · What an item needs: its width, and the order of the boxes in a frame. · uses 1, used by 0
