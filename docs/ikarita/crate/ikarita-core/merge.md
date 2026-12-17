---
type: Part
title: "module ikarita-core::merge"
description: "The merge of the relations (07a, \"The merge of the relations\"; 02b, D48): drop, group, `found`, `exact` and the order."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::merge`

# module `ikarita-core::merge`

- Kind: module
- Code: [`crates/core/src/merge.rs`](../../../../crates/core/src/merge.rs)

## What it does

> The merge of the relations (07a, "The merge of the relations"; 02b,
> D48): drop, group, `found`, `exact` and the order.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/merge.rs:6`](../../../../crates/core/src/merge.rs#L6)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:16`](../../../../crates/core/src/build.rs#L16)
- [module `ikarita-core::join`](join.md) · approximate · `use` line · [`crates/core/src/join.rs:12`](../../../../crates/core/src/join.rs#L12)
- [module `ikarita-core::runs`](runs.md) · approximate · `use` line · [`crates/core/src/runs.rs:10`](../../../../crates/core/src/runs.rs#L10)
- [module `ikarita-core::served`](served.md) · approximate · `use` line · [`crates/core/src/served.rs:11`](../../../../crates/core/src/served.rs#L11)
- [module `ikarita-core::services`](services.md) · approximate · `use` line · [`crates/core/src/services.rs:13`](../../../../crates/core/src/services.rs#L13)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__join["module join"]
  crate__ikarita_core__merge["module merge"]:::this
  crate__ikarita_core__runs["module runs"]
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__services["module services"]
  crate__ikarita_core__build -.-> crate__ikarita_core__merge
  crate__ikarita_core__join -.-> crate__ikarita_core__merge
  crate__ikarita_core__merge -.-> crate__ikarita_model
  crate__ikarita_core__runs -.-> crate__ikarita_core__merge
  crate__ikarita_core__served -.-> crate__ikarita_core__merge
  crate__ikarita_core__services -.-> crate__ikarita_core__merge
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
