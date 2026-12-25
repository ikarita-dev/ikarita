---
type: Part
title: "module ikarita-core::flow::around"
description: "The places around `src/`: the quiet boxes at the right, and the stores and the services below."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::around`

# module `ikarita-core::flow::around`

- Kind: module
- Code: [`crates/core/src/flow/around.rs`](../../../../../crates/core/src/flow/around.rs)

## What it does

> The places around `src/`: the quiet boxes at the right, and the stores
> and the services below.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/around.rs:6`](../../../../../crates/core/src/flow/around.rs#L6)
- [module `ikarita-core::flow::layout`](layout.md) · approximate · `use` line · [`crates/core/src/flow/around.rs:9`](../../../../../crates/core/src/flow/around.rs#L9)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/around.rs:10`](../../../../../crates/core/src/flow/around.rs#L10)
- [module `ikarita-core::places`](../places.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/around.rs:11`](../../../../../crates/core/src/flow/around.rs#L11)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/around.rs:12`](../../../../../crates/core/src/flow/around.rs#L12)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__around["module around"]:::this
  crate__ikarita_core__flow__layout["module layout"]
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__places["module places"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__around -.-> crate__ikarita_model
  crate__ikarita_core__flow__around -.-> crate__ikarita_core__flow__layout
  crate__ikarita_core__flow__around -.-> crate__ikarita_core__levels
  crate__ikarita_core__flow__around -.-> crate__ikarita_core__places
  crate__ikarita_core__flow__around -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
