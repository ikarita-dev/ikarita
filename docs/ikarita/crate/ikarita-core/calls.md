---
type: Part
title: "module ikarita-core::calls"
description: "The line from a website to its API (22c, \"The line from a website to its API\"; D310, D311): each call of a file of a website to a path of its own site goes to the part that serves that path."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::calls`

# module `ikarita-core::calls`

- Kind: module
- Code: [`crates/core/src/calls.rs`](../../../../crates/core/src/calls.rs)

## What it does

> The line from a website to its API (22c, "The line from a website to
> its API"; D310, D311): each call of a file of a website to a path of its
> own site goes to the part that serves that path.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/calls.rs:8`](../../../../crates/core/src/calls.rs#L8)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/calls.rs:11`](../../../../crates/core/src/calls.rs#L11)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/calls.rs:12`](../../../../crates/core/src/calls.rs#L12)
- [module `ikarita-core::served`](served.md) · approximate · `use` line, path in the code · [`crates/core/src/calls.rs:13`](../../../../crates/core/src/calls.rs#L13)

Indirect: 29 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:11`](../../../../crates/core/src/build.rs#L11)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:111`](../../../../crates/core/src/not_looked_for.rs#L111)
- [module `ikarita-core::served`](served.md) · approximate · `use` line, path in the code · [`crates/core/src/served.rs:14`](../../../../crates/core/src/served.rs#L14)

Indirect: 26 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__calls["module calls"]:::this
  crate__ikarita_core__merge["module merge"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__build -.-> crate__ikarita_core__calls
  crate__ikarita_core__calls -.-> crate__ikarita_model
  crate__ikarita_core__calls -.-> crate__ikarita_core__merge
  crate__ikarita_core__calls -.-> crate__ikarita_core__run
  crate__ikarita_core__calls -.-> crate__ikarita_core__served
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__calls
  crate__ikarita_core__served -.-> crate__ikarita_core__calls
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
