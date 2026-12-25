---
type: Part
title: "module ikarita-core::flow::ends"
description: "The boxes at the two ends of a relation: a relation of a part inside a folder is a relation of the box of this folder (33c, 33d)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::ends`

# module `ikarita-core::flow::ends`

- Kind: module
- Code: [`crates/core/src/flow/ends.rs`](../../../../../crates/core/src/flow/ends.rs)

## What it does

> The boxes at the two ends of a relation: a relation of a part inside a
> folder is a relation of the box of this folder (33c, 33d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/ends.rs:6`](../../../../../crates/core/src/flow/ends.rs#L6)
- [module `ikarita-core::flow::level`](level.md) · approximate · `use` line · [`crates/core/src/flow/ends.rs:8`](../../../../../crates/core/src/flow/ends.rs#L8)
- [module `ikarita-core::flow::source`](source.md) · approximate · `use` line · [`crates/core/src/flow/ends.rs:9`](../../../../../crates/core/src/flow/ends.rs#L9)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/ends.rs:11`](../../../../../crates/core/src/flow/ends.rs#L11)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-core::flow::level`](level.md) · approximate · `use` line · [`crates/core/src/flow/level.rs:9`](../../../../../crates/core/src/flow/level.rs#L9)
- [module `ikarita-core::flow::outside`](outside.md) · approximate · `use` line · [`crates/core/src/flow/outside.rs:8`](../../../../../crates/core/src/flow/outside.rs#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__ends["module ends"]:::this
  crate__ikarita_core__flow__level["module level"]
  crate__ikarita_core__flow__outside["module outside"]
  crate__ikarita_core__flow__source["module source"]
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__ends -.-> crate__ikarita_model
  crate__ikarita_core__flow__ends -.-> crate__ikarita_core__flow__level
  crate__ikarita_core__flow__ends -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__ends -.-> crate__ikarita_core__request
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__flow__ends
  crate__ikarita_core__flow__outside -.-> crate__ikarita_core__flow__ends
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
