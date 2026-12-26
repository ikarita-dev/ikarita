---
type: Part
title: "module ikarita-core::flow::texts"
description: "The words on the boxes of a flow (33c, \"The form\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::texts`

# module `ikarita-core::flow::texts`

- Kind: module
- Code: [`crates/core/src/flow/texts.rs`](../../../../../crates/core/src/flow/texts.rs)

## What it does

> The words on the boxes of a flow (33c, "The form").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/flow/texts.rs:5`](../../../../../crates/core/src/flow/texts.rs#L5)
- [module `ikarita-core::flow::source`](source.md) · approximate · `use` line · [`crates/core/src/flow/texts.rs:7`](../../../../../crates/core/src/flow/texts.rs#L7)

## Used by

- [module `ikarita-core::flow::boxes`](boxes.md) · approximate · `use` line · [`crates/core/src/flow/boxes.rs:10`](../../../../../crates/core/src/flow/boxes.rs#L10)
- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line · [`crates/core/src/flow/facts.rs:19`](../../../../../crates/core/src/flow/facts.rs#L19)
- [module `ikarita-core::flow::layout`](layout.md) · approximate · `use` line · [`crates/core/src/flow/layout.rs:5`](../../../../../crates/core/src/flow/layout.rs#L5)
- [module `ikarita-core::flow::outside`](outside.md) · approximate · `use` line · [`crates/core/src/flow/outside.rs:9`](../../../../../crates/core/src/flow/outside.rs#L9)
- [module `ikarita-core::flow::pages`](pages.md) · approximate · `use` line · [`crates/core/src/flow/pages.rs:7`](../../../../../crates/core/src/flow/pages.rs#L7)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__boxes["module boxes"]
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__layout["module layout"]
  crate__ikarita_core__flow__outside["module outside"]
  crate__ikarita_core__flow__pages["module pages"]
  crate__ikarita_core__flow__source["module source"]
  crate__ikarita_core__flow__texts["module texts"]:::this
  crate__ikarita_core__flow__boxes -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__layout -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__outside -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__pages -.-> crate__ikarita_core__flow__texts
  crate__ikarita_core__flow__texts -.-> crate__ikarita_model
  crate__ikarita_core__flow__texts -.-> crate__ikarita_core__flow__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
