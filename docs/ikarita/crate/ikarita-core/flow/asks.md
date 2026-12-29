---
type: Part
title: "module ikarita-core::flow::asks"
description: "Who asks whom in `src/` (33c, D834): from the steps of the requests, not from the `use` lines."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::asks`

# module `ikarita-core::flow::asks`

- Kind: module
- Code: [`crates/core/src/flow/asks.rs`](../../../../../crates/core/src/flow/asks.rs)

## What it does

> Who asks whom in `src/` (33c, D834): from the steps of the requests, not
> from the `use` lines.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/asks.rs:6`](../../../../../crates/core/src/flow/asks.rs#L6)
- [module `ikarita-core::flow::source`](source.md) · approximate · `use` line · [`crates/core/src/flow/asks.rs:9`](../../../../../crates/core/src/flow/asks.rs#L9)

## Used by

- [module `ikarita-core::flow::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/apps.rs:8`](../../../../../crates/core/src/flow/apps.rs#L8)
- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line · [`crates/core/src/flow/facts.rs:12`](../../../../../crates/core/src/flow/facts.rs#L12)
- [module `ikarita-core::flow::module`](module.md) · approximate · `use` line · [`crates/core/src/flow/module.rs:9`](../../../../../crates/core/src/flow/module.rs#L9)
- [module `ikarita-core::flow::ways`](ways.md) · approximate · `use` line · [`crates/core/src/flow/ways.rs:9`](../../../../../crates/core/src/flow/ways.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__apps["module apps"]
  crate__ikarita_core__flow__asks["module asks"]:::this
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__module["module module"]
  crate__ikarita_core__flow__source["module source"]
  crate__ikarita_core__flow__ways["module ways"]
  crate__ikarita_core__flow__apps -.-> crate__ikarita_core__flow__asks
  crate__ikarita_core__flow__asks -.-> crate__ikarita_model
  crate__ikarita_core__flow__asks -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__asks
  crate__ikarita_core__flow__module -.-> crate__ikarita_core__flow__asks
  crate__ikarita_core__flow__ways -.-> crate__ikarita_core__flow__asks
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
