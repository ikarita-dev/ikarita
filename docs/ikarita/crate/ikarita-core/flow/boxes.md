---
type: Part
title: "module ikarita-core::flow::boxes"
description: "The boxes of `src/` (33c): the column of each folder and file from what a request reaches in it, and its words."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::boxes`

# module `ikarita-core::flow::boxes`

- Kind: module
- Code: [`crates/core/src/flow/boxes.rs`](../../../../../crates/core/src/flow/boxes.rs)

## What it does

> The boxes of `src/` (33c): the column of each folder and file from what a
> request reaches in it, and its words. No list of names says what is a
> helper (D832).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/boxes.rs:7`](../../../../../crates/core/src/flow/boxes.rs#L7)
- [module `ikarita-core::flow::source`](source.md) · approximate · `use` line · [`crates/core/src/flow/boxes.rs:9`](../../../../../crates/core/src/flow/boxes.rs#L9)
- [module `ikarita-core::flow::texts`](texts.md) · approximate · `use` line · [`crates/core/src/flow/boxes.rs:10`](../../../../../crates/core/src/flow/boxes.rs#L10)
- [module `ikarita-core::flow::ways`](ways.md) · approximate · `use` line · [`crates/core/src/flow/boxes.rs:11`](../../../../../crates/core/src/flow/boxes.rs#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/facts.rs:13`](../../../../../crates/core/src/flow/facts.rs#L13)
- [module `ikarita-core::flow::module`](module.md) · approximate · `use` line · [`crates/core/src/flow/module.rs:10`](../../../../../crates/core/src/flow/module.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__boxes["module boxes"]:::this
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__module["module module"]
  crate__ikarita_core__flow__source["module source"]
  crate__ikarita_core__flow__texts["module texts"]
  crate__ikarita_core__flow__ways["module ways"]
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_model
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_core__flow__ways
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__boxes
  crate__ikarita_core__flow__module -.-> crate__ikarita_core__flow__boxes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
