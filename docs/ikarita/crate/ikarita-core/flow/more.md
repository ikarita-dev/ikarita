---
type: Part
title: "module ikarita-core::flow::more"
description: "The helpers that the picture has room for (33c): the ones that the most parts use, then `+N more`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::more`

# module `ikarita-core::flow::more`

- Kind: module
- Code: [`crates/core/src/flow/more.rs`](../../../../../crates/core/src/flow/more.rs)

## What it does

> The helpers that the picture has room for (33c): the ones that the most
> parts use, then `+N more`. The view Change shows each changed one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/more.rs:7`](../../../../../crates/core/src/flow/more.rs#L7)
- [module `ikarita-core::flow::source`](source.md) · approximate · `use` line · [`crates/core/src/flow/more.rs:9`](../../../../../crates/core/src/flow/more.rs#L9)
- [module `ikarita-core::request`](../request.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/more.rs:11`](../../../../../crates/core/src/flow/more.rs#L11)

## Used by

- [module `ikarita-core::flow::level`](level.md) · approximate · path in the code · [`crates/core/src/flow/level.rs:180`](../../../../../crates/core/src/flow/level.rs#L180)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__level["module level"]
  crate__ikarita_core__flow__more["module more"]:::this
  crate__ikarita_core__flow__source["module source"]
  crate__ikarita_core__request["module request"]:::outside
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__flow__more
  crate__ikarita_core__flow__more -.-> crate__ikarita_model
  crate__ikarita_core__flow__more -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__more -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
