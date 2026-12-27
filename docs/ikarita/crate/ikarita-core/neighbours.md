---
type: Part
title: "module ikarita-core::neighbours"
description: "The neighbours of each part, for the card and the committed map (07b, \"The neighbours of a part\", D40, D43, D48, D49): the direct parts that it uses and that use it, on the level that it is on, and the number of indirect parts."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::neighbours`

# module `ikarita-core::neighbours`

- Kind: module
- Code: [`crates/core/src/neighbours.rs`](../../../../crates/core/src/neighbours.rs)

## What it does

> The neighbours of each part, for the card and the committed map (07b,
> "The neighbours of a part", D40, D43, D48, D49): the direct parts that
> it uses and that use it, on the level that it is on, and the number of
> indirect parts.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/neighbours.rs:10`](../../../../crates/core/src/neighbours.rs#L10)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line · [`crates/core/src/neighbours.rs:12`](../../../../crates/core/src/neighbours.rs#L12)

Indirect: 30 more parts, through the parts above.

## Used by

- [module `ikarita-core::impact`](impact.md) · approximate · `use` line, path in the code · [`crates/core/src/impact.rs:12`](../../../../crates/core/src/impact.rs#L12)
- [module `ikarita-core::pages`](pages.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/core/src/pages.rs:24`](../../../../crates/core/src/pages.rs#L24)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__impact["module impact"]
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__neighbours["module neighbours"]:::this
  crate__ikarita_core__pages["module pages"]
  crate__ikarita_core__impact -.-> crate__ikarita_core__neighbours
  crate__ikarita_core__neighbours -.-> crate__ikarita_model
  crate__ikarita_core__neighbours -.-> crate__ikarita_core__levels
  crate__ikarita_core__pages -.-> crate__ikarita_core__neighbours
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
