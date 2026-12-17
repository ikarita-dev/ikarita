---
type: Part
title: "module ikarita-core::run"
description: "The run of the readers (07a, \"The run\"): which readers recognise the files, their run at the same time, and their errors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::run`

# module `ikarita-core::run`

- Kind: module
- Code: [`crates/core/src/run.rs`](../../../../crates/core/src/run.rs)

## What it does

> The run of the readers (07a, "The run"): which readers recognise the
> files, their run at the same time, and their errors.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/core/src/run.rs:6`](../../../../crates/core/src/run.rs#L6)
- [module `ikarita-core::error`](error.md) · approximate · `use` line, path in the code · [`crates/core/src/run.rs:8`](../../../../crates/core/src/run.rs#L8)
- [module `ikarita-core::levels`](levels.md) · approximate · path in the code · [`crates/core/src/run.rs:92`](../../../../crates/core/src/run.rs#L92)

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:18`](../../../../crates/core/src/build.rs#L18)
- [module `ikarita-core::check`](check.md) · approximate · `use` line · [`crates/core/src/check.rs:12`](../../../../crates/core/src/check.rs#L12)
- [module `ikarita-core::join`](join.md) · approximate · `use` line · [`crates/core/src/join.rs:13`](../../../../crates/core/src/join.rs#L13)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · `use` line · [`crates/core/src/not_looked_for.rs:6`](../../../../crates/core/src/not_looked_for.rs#L6)
- [module `ikarita-core::served`](served.md) · approximate · `use` line · [`crates/core/src/served.rs:12`](../../../../crates/core/src/served.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__check["module check"]
  crate__ikarita_core__error["module error"]
  crate__ikarita_core__join["module join"]
  crate__ikarita_core__levels["module levels"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]:::this
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__build -.-> crate__ikarita_core__run
  crate__ikarita_core__check -.-> crate__ikarita_core__run
  crate__ikarita_core__join -.-> crate__ikarita_core__run
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__run
  crate__ikarita_core__run -.-> crate__ikarita_model
  crate__ikarita_core__run -.-> crate__ikarita_core__error
  crate__ikarita_core__run -.-> crate__ikarita_core__levels
  crate__ikarita_core__served -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
