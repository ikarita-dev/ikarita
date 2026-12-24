---
type: Part
title: "module ikarita-core::flow::layout"
description: "The places of a flow (33c, \"The form\"): `src/` with its three columns, the pages with the files for the browser at the right, the quiet boxes, and the stores and the services below."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::layout`

# module `ikarita-core::flow::layout`

- Kind: module
- Code: [`crates/core/src/flow/layout.rs`](../../../../../crates/core/src/flow/layout.rs)

## What it does

> The places of a flow (33c, "The form"): `src/` with its three columns,
> the pages with the files for the browser at the right, the quiet boxes,
> and the stores and the services below.

## Entry points and pages

None.

## Uses

- [module `ikarita-core::flow::texts`](texts.md) · approximate · `use` line · [`crates/core/src/flow/layout.rs:5`](../../../../../crates/core/src/flow/layout.rs#L5)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line · [`crates/core/src/flow/layout.rs:7`](../../../../../crates/core/src/flow/layout.rs#L7)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line · [`crates/core/src/flow/layout.rs:8`](../../../../../crates/core/src/flow/layout.rs#L8)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/layout.rs:9`](../../../../../crates/core/src/flow/layout.rs#L9)
- [module `ikarita-core::tree`](../tree.md) · approximate · `use` line · [`crates/core/src/flow/layout.rs:10`](../../../../../crates/core/src/flow/layout.rs#L10)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-core::flow::around`](around.md) · approximate · `use` line · [`crates/core/src/flow/around.rs:9`](../../../../../crates/core/src/flow/around.rs#L9)
- [module `ikarita-core::flow::lines`](lines.md) · approximate · `use` line · [`crates/core/src/flow/lines.rs:5`](../../../../../crates/core/src/flow/lines.rs#L5)
- [module `ikarita-core::flow::places`](places.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/places.rs:4`](../../../../../crates/core/src/flow/places.rs#L4)
- [module `ikarita-core::flow::roads`](roads.md) · approximate · `use` line · [`crates/core/src/flow/roads.rs:8`](../../../../../crates/core/src/flow/roads.rs#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__flow__around["module around"]
  crate__ikarita_core__flow__layout["module layout"]:::this
  crate__ikarita_core__flow__lines["module lines"]
  crate__ikarita_core__flow__places["module places"]
  crate__ikarita_core__flow__roads["module roads"]
  crate__ikarita_core__flow__texts["module texts"]
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__tree["module tree"]:::outside
  crate__ikarita_core__flow__around -.-> crate__ikarita_core__flow__layout
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__levels
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__places
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__request
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__tree
  crate__ikarita_core__flow__lines -.-> crate__ikarita_core__flow__layout
  crate__ikarita_core__flow__places -.-> crate__ikarita_core__flow__layout
  crate__ikarita_core__flow__roads -.-> crate__ikarita_core__flow__layout
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
