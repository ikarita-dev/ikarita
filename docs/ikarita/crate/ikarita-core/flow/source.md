---
type: Part
title: "module ikarita-core::flow::source"
description: "The folder of the code of an App, and the box that holds each path in it: `src/`, or the folder of a module whose code is in several folders."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::source`

# module `ikarita-core::flow::source`

- Kind: module
- Code: [`crates/core/src/flow/source.rs`](../../../../../crates/core/src/flow/source.rs)

## What it does

> The folder of the code of an App, and the box that holds each path in it:
> `src/`, or the folder of a module whose code is in several folders.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/source.rs:6`](../../../../../crates/core/src/flow/source.rs#L6)

## Used by

- [module `ikarita-core::flow::asks`](asks.md) · approximate · `use` line · [`crates/core/src/flow/asks.rs:9`](../../../../../crates/core/src/flow/asks.rs#L9)
- [module `ikarita-core::flow::boxes`](boxes.md) · approximate · `use` line · [`crates/core/src/flow/boxes.rs:9`](../../../../../crates/core/src/flow/boxes.rs#L9)
- [module `ikarita-core::flow::ends`](ends.md) · approximate · `use` line · [`crates/core/src/flow/ends.rs:9`](../../../../../crates/core/src/flow/ends.rs#L9)
- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/facts.rs:13`](../../../../../crates/core/src/flow/facts.rs#L13)
- [module `ikarita-core::flow::module`](module.md) · approximate · `use` line · [`crates/core/src/flow/module.rs:12`](../../../../../crates/core/src/flow/module.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__asks["module asks"]
  crate__ikarita_core__flow__boxes["module boxes"]
  crate__ikarita_core__flow__ends["module ends"]
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__module["module module"]
  crate__ikarita_core__flow__source["module source"]:::this
  crate__ikarita_core__flow__asks -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__ends -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__module -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__source -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
