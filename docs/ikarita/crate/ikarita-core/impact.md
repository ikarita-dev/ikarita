---
type: Part
title: "module ikarita-core::impact"
description: "The reference walk of the impact view (07d, D47, D49, D140)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::impact`

# module `ikarita-core::impact`

- Kind: module
- Code: [`crates/core/src/impact.rs`](../../../../crates/core/src/impact.rs)

## What it does

> The reference walk of the impact view (07d, D47, D49, D140). Only the
> tests use it: they write `expected/impact.json` with it, and the test
> of the page compares the marks of the script with that file. The tool
> never calls it; the script in the page runs the walk.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/impact.rs:8`](../../../../crates/core/src/impact.rs#L8)
- [module `ikarita-core::flow`](flow.md) · approximate · `use` line · [`crates/core/src/impact.rs:10`](../../../../crates/core/src/impact.rs#L10)
- [module `ikarita-core::levels`](levels.md) · approximate · `use` line, path in the code · [`crates/core/src/impact.rs:11`](../../../../crates/core/src/impact.rs#L11)
- [module `ikarita-core::neighbours`](neighbours.md) · approximate · `use` line, path in the code · [`crates/core/src/impact.rs:12`](../../../../crates/core/src/impact.rs#L12)
- [module `ikarita-core::request`](request.md) · approximate · `use` line, path in the code · [`crates/core/src/impact.rs:13`](../../../../crates/core/src/impact.rs#L13)

Indirect: 30 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]
  crate__ikarita_core__impact["module impact"]:::this
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__neighbours["module neighbours"]
  crate__ikarita_core__request["module request"]
  crate__ikarita_core__impact -.-> crate__ikarita_model
  crate__ikarita_core__impact -.-> crate__ikarita_core__flow
  crate__ikarita_core__impact -.-> crate__ikarita_core__levels
  crate__ikarita_core__impact -.-> crate__ikarita_core__neighbours
  crate__ikarita_core__impact -.-> crate__ikarita_core__request
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
