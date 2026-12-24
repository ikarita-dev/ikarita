---
type: Part
title: "module ikarita-core::flow::roads"
description: "The way of each line of a flow: through the lanes beside the columns, so that no line passes a box."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::roads`

# module `ikarita-core::flow::roads`

- Kind: module
- Code: [`crates/core/src/flow/roads.rs`](../../../../../crates/core/src/flow/roads.rs)

## What it does

> The way of each line of a flow: through the lanes beside the columns, so
> that no line passes a box. Several lines of one lane lie on each other.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/roads.rs:4`](../../../../../crates/core/src/flow/roads.rs#L4)
- [module `ikarita-core::flow::layout`](layout.md) · approximate · `use` line · [`crates/core/src/flow/roads.rs:8`](../../../../../crates/core/src/flow/roads.rs#L8)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/roads.rs:9`](../../../../../crates/core/src/flow/roads.rs#L9)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-core::flow::lines`](lines.md) · approximate · `use` line · [`crates/core/src/flow/lines.rs:7`](../../../../../crates/core/src/flow/lines.rs#L7)
- [module `ikarita-core::flow::places`](places.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/places.rs:6`](../../../../../crates/core/src/flow/places.rs#L6)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__layout["module layout"]
  crate__ikarita_core__flow__lines["module lines"]
  crate__ikarita_core__flow__places["module places"]
  crate__ikarita_core__flow__roads["module roads"]:::this
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__lines -.-> crate__ikarita_core__flow__roads
  crate__ikarita_core__flow__places -.-> crate__ikarita_core__flow__roads
  crate__ikarita_core__flow__roads -.-> crate__ikarita_model
  crate__ikarita_core__flow__roads -.-> crate__ikarita_core__flow__layout
  crate__ikarita_core__flow__roads -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
