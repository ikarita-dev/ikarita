---
type: Part
title: "module ikarita-core::runs"
description: "The join of a job (21c, \"The relations of a job\"; D281): each `RunsFact` names the `main` of a Worker and a handler, and the core finds the part that runs the job, as the join of a served folder finds the Worker (19d)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::runs`

# module `ikarita-core::runs`

- Kind: module
- Code: [`crates/core/src/runs.rs`](../../../../crates/core/src/runs.rs)

## What it does

> The join of a job (21c, "The relations of a job"; D281): each
> `RunsFact` names the `main` of a Worker and a handler, and the core
> finds the part that runs the job, as the join of a served folder finds
> the Worker (19d).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/runs.rs:8`](../../../../crates/core/src/runs.rs#L8)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/runs.rs:10`](../../../../crates/core/src/runs.rs#L10)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/runs.rs:11`](../../../../crates/core/src/runs.rs#L11)
- [module `ikarita-core::served`](served.md) · approximate · `use` line, path in the code · [`crates/core/src/runs.rs:12`](../../../../crates/core/src/runs.rs#L12)

Indirect: 28 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:27`](../../../../crates/core/src/build.rs#L27)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:110`](../../../../crates/core/src/not_looked_for.rs#L110)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__merge["module merge"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__runs["module runs"]:::this
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__build -.-> crate__ikarita_core__runs
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__runs
  crate__ikarita_core__runs -.-> crate__ikarita_model
  crate__ikarita_core__runs -.-> crate__ikarita_core__merge
  crate__ikarita_core__runs -.-> crate__ikarita_core__run
  crate__ikarita_core__runs -.-> crate__ikarita_core__served
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
