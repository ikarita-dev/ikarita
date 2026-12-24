---
type: Part
title: "module ikarita-core::flow::source"
description: "The folder of the code of an App (`src/`), and the box that holds each path in it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::source`

# module `ikarita-core::flow::source`

- Kind: module
- Code: [`crates/core/src/flow/source.rs`](../../../../../crates/core/src/flow/source.rs)

## What it does

> The folder of the code of an App (`src/`), and the box that holds each
> path in it.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-core::flow::asks`](asks.md) · approximate · `use` line · [`crates/core/src/flow/asks.rs:9`](../../../../../crates/core/src/flow/asks.rs#L9)
- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/facts.rs:12`](../../../../../crates/core/src/flow/facts.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_core__flow__asks["module asks"]
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__source["module source"]:::this
  crate__ikarita_core__flow__asks -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__source
  classDef this stroke-width:3px
```
