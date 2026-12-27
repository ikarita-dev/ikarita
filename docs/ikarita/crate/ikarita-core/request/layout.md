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
- [module `ikarita-core::places`](../places.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/layout/quiet.rs:5`](../../../../../crates/core/src/request/layout/quiet.rs#L5)
- [module `ikarita-core::request::shapes`](shapes.md) · approximate · `use` line, path in the code · [`crates/core/src/request/layout.rs:7`](../../../../../crates/core/src/request/layout.rs#L7)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/request/layout.rs:9`](../../../../../crates/core/src/request/layout.rs#L9)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-core::request::drawing`](drawing.md) · approximate · `use` line, path in the code · [`crates/core/src/request/drawing.rs:9`](../../../../../crates/core/src/request/drawing.rs#L9)
- [module `ikarita-core::request::inside`](inside.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/inside/layout.rs:10`](../../../../../crates/core/src/request/inside/layout.rs#L10)
- [module `ikarita-core::request::items`](items.md) · approximate · `use` line · [`crates/core/src/request/items.rs:10`](../../../../../crates/core/src/request/items.rs#L10)
- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:12`](../../../../../crates/core/src/request/level.rs#L12)
- [module `ikarita-core::request::work`](work.md) · approximate · 1 relation of a part inside · [`crates/core/src/request/work/below.rs:8`](../../../../../crates/core/src/request/work/below.rs#L8)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request__drawing["module drawing"]
  crate__ikarita_core__request__inside["module inside"]
  crate__ikarita_core__request__items["module items"]
  crate__ikarita_core__request__layout["module layout"]:::this
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__shapes["module shapes"]
  crate__ikarita_core__request__work["module work"]
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__request__drawing -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__inside -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__items -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__layout -.-> crate__ikarita_model
  crate__ikarita_core__request__layout -.-> crate__ikarita_core__places
  crate__ikarita_core__request__layout -.-> crate__ikarita_core__request__shapes
  crate__ikarita_core__request__layout -.-> crate__ikarita_core__tree
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__layout
  crate__ikarita_core__request__work -.-> crate__ikarita_core__request__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 3 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__tree["module tree"]:::outside
  subgraph crate__ikarita_core__request__layout ["module layout"]
    crate__ikarita_core__request__layout__quiet["module quiet"]
    crate__ikarita_core__request__layout__sizes["module sizes"]
  end
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__places
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__request__layout__sizes
  crate__ikarita_core__request__layout__quiet -.-> crate__ikarita_core__tree
  crate__ikarita_core__request__layout__sizes -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-core::request::layout::quiet`](layout/quiet.md) · The place of the quiet boxes in the picture of a request (33a, D759). · uses 3, used by 0

### Row 2

- [module `ikarita-core::request::layout::sizes`](layout/sizes.md) · What an item needs: its width, and the order of the boxes in a frame. · uses 1, used by 1
