---
type: Part
title: "module ikarita-core::not_looked_for"
description: "What the map did not look for (07a; 02b, D46): the general entries, the entries of each reader that ran and the entries of the core."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::not_looked_for`

# module `ikarita-core::not_looked_for`

- Kind: module
- Code: [`crates/core/src/not_looked_for.rs`](../../../../crates/core/src/not_looked_for.rs)

## What it does

> What the map did not look for (07a; 02b, D46): the general entries,
> the entries of each reader that ran and the entries of the core.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/not_looked_for.rs:4`](../../../../crates/core/src/not_looked_for.rs#L4)
- [module `ikarita-core::join`](join.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:49`](../../../../crates/core/src/not_looked_for.rs#L49)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/not_looked_for.rs:6`](../../../../crates/core/src/not_looked_for.rs#L6)
- [module `ikarita-core::served`](served.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:49`](../../../../crates/core/src/not_looked_for.rs#L49)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:16`](../../../../crates/core/src/build.rs#L16)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__join["module join"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]:::this
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__build -.-> crate__ikarita_core__not_Ulooked_Ufor
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_model
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__join
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__run
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__served
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
