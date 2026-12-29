---
type: Part
title: "module ikarita-core::flow::ways"
description: "Finds where a request comes in: the files that put addresses into an app that a program starts, each with its own URLs and the way in that it starts too."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::ways`

# module `ikarita-core::flow::ways`

- Kind: module
- Code: [`crates/core/src/flow/ways.rs`](../../../../../crates/core/src/flow/ways.rs)

## What it does

The description file:

> Finds where a request comes in: the files that put addresses into an app that a program starts, each with its own URLs and the way in that it starts too.

Written by claude-code/claude-opus-5-6 on 2026-12-29, for commit d25f962. The code changed after this text.

The doc comment:

> The ways in of an App (33k): the files that put addresses into an app that
> a program starts, the one with the most URLs first.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/ways.rs:7`](../../../../../crates/core/src/flow/ways.rs#L7)
- [module `ikarita-core::flow::asks`](asks.md) · approximate · `use` line · [`crates/core/src/flow/ways.rs:9`](../../../../../crates/core/src/flow/ways.rs#L9)
- [module `ikarita-core::flow::source`](source.md) · approximate · `use` line · [`crates/core/src/flow/ways.rs:10`](../../../../../crates/core/src/flow/ways.rs#L10)
- [module `ikarita-core::flow::texts`](texts.md) · approximate · `use` line · [`crates/core/src/flow/ways.rs:11`](../../../../../crates/core/src/flow/ways.rs#L11)

## Used by

- [module `ikarita-core::flow::boxes`](boxes.md) · approximate · `use` line · [`crates/core/src/flow/boxes.rs:11`](../../../../../crates/core/src/flow/boxes.rs#L11)
- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line · [`crates/core/src/flow/facts.rs:20`](../../../../../crates/core/src/flow/facts.rs#L20)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__asks["module asks"]
  crate__ikarita_core__flow__boxes["module boxes"]
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__source["module source"]
  crate__ikarita_core__flow__texts["module texts"]
  crate__ikarita_core__flow__ways["module ways"]:::this
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_core__flow__ways
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__ways
  crate__ikarita_core__flow__ways -.-> crate__ikarita_model
  crate__ikarita_core__flow__ways -.-> crate__ikarita_core__flow__asks
  crate__ikarita_core__flow__ways -.-> crate__ikarita_core__flow__source
  crate__ikarita_core__flow__ways -.-> crate__ikarita_core__flow__texts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
