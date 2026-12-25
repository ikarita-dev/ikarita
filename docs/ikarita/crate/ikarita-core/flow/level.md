---
type: Part
title: "module ikarita-core::flow::level"
description: "The level of an App with a flow (33c): its boxes, and the lines between them."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::level`

# module `ikarita-core::flow::level`

- Kind: module
- Code: [`crates/core/src/flow/level.rs`](../../../../../crates/core/src/flow/level.rs)

## What it does

> The level of an App with a flow (33c): its boxes, and the lines between
> them. A line that several boxes share shows one time; the real pairs of
> the boxes are quiet lines.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/level.rs:7`](../../../../../crates/core/src/flow/level.rs#L7)
- [module `ikarita-core::build`](../build.md) · approximate · `use` line · [`crates/core/src/flow/level.rs:11`](../../../../../crates/core/src/flow/level.rs#L11)
- [module `ikarita-core::flow::ends`](ends.md) · approximate · `use` line · [`crates/core/src/flow/level.rs:9`](../../../../../crates/core/src/flow/level.rs#L9)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/level.rs:12`](../../../../../crates/core/src/flow/level.rs#L12)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line · [`crates/core/src/flow/level.rs:13`](../../../../../crates/core/src/flow/level.rs#L13)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-core::flow::ends`](ends.md) · approximate · `use` line · [`crates/core/src/flow/ends.rs:8`](../../../../../crates/core/src/flow/ends.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]:::outside
  crate__ikarita_core__flow__ends["module ends"]
  crate__ikarita_core__flow__level["module level"]:::this
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__ends -.-> crate__ikarita_core__flow__level
  crate__ikarita_core__flow__level -.-> crate__ikarita_model
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__build
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__flow__ends
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__levels
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
