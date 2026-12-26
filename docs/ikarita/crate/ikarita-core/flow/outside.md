---
type: Part
title: "module ikarita-core::flow::outside"
description: "The words of the boxes outside an App (33c): what the App does with a service, and what a request can reach in the database."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::flow`](../flow.md) › module `ikarita-core::flow::outside`

# module `ikarita-core::flow::outside`

- Kind: module
- Code: [`crates/core/src/flow/outside.rs`](../../../../../crates/core/src/flow/outside.rs)

## What it does

> The words of the boxes outside an App (33c): what the App does with a
> service, and what a request can reach in the database.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/flow/outside.rs:6`](../../../../../crates/core/src/flow/outside.rs#L6)
- [module `ikarita-core::flow::ends`](ends.md) · approximate · `use` line · [`crates/core/src/flow/outside.rs:8`](../../../../../crates/core/src/flow/outside.rs#L8)
- [module `ikarita-core::flow::texts`](texts.md) · approximate · `use` line · [`crates/core/src/flow/outside.rs:9`](../../../../../crates/core/src/flow/outside.rs#L9)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-core::flow::facts`](facts.md) · approximate · `use` line · [`crates/core/src/flow/facts.rs:16`](../../../../../crates/core/src/flow/facts.rs#L16)
- [module `ikarita-core::flow::level`](level.md) · approximate · `use` line · [`crates/core/src/flow/level.rs:10`](../../../../../crates/core/src/flow/level.rs#L10)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow__ends["module ends"]
  crate__ikarita_core__flow__facts["module facts"]
  crate__ikarita_core__flow__level["module level"]
  crate__ikarita_core__flow__outside["module outside"]:::this
  crate__ikarita_core__flow__texts["module texts"]
  crate__ikarita_core__flow__facts -.-> crate__ikarita_core__flow__outside
  crate__ikarita_core__flow__level -.-> crate__ikarita_core__flow__outside
  crate__ikarita_core__flow__outside -.-> crate__ikarita_model
  crate__ikarita_core__flow__outside -.-> crate__ikarita_core__flow__ends
  crate__ikarita_core__flow__outside -.-> crate__ikarita_core__flow__texts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
