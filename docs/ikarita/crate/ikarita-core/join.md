---
type: Part
title: "module ikarita-core::join"
description: "The join by a shared name (07e, D78): each binding fact of the code becomes zero, one or more facts with `to`, by the candidates of its name, the top parts that run its code (D136), the Wrangler files whose Worker they are (D361), and else their Wrangler folders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-core`](../ikarita-core.md) › module `ikarita-core::join`

# module `ikarita-core::join`

- Kind: module
- Code: [`crates/core/src/join.rs`](../../../../crates/core/src/join.rs)

## What it does

> The join by a shared name (07e, D78): each binding fact of the code
> becomes zero, one or more facts with `to`, by the candidates of its
> name, the top parts that run its code (D136), the Wrangler files whose
> Worker they are (D361), and else their Wrangler folders.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/join.rs:9`](../../../../crates/core/src/join.rs#L9)
- [module `ikarita-core::merge`](merge.md) · approximate · `use` line · [`crates/core/src/join.rs:12`](../../../../crates/core/src/join.rs#L12)
- [module `ikarita-core::run`](run.md) · approximate · `use` line · [`crates/core/src/join.rs:13`](../../../../crates/core/src/join.rs#L13)
- [module `ikarita-core::served`](served.md) · approximate · `use` line, path in the code · [`crates/core/src/join.rs:14`](../../../../crates/core/src/join.rs#L14)

Indirect: 28 more parts, through the parts above.

## Used by

- [module `ikarita-core::build`](build.md) · approximate · `use` line · [`crates/core/src/build.rs:20`](../../../../crates/core/src/build.rs#L20)
- [module `ikarita-core::not_looked_for`](not_looked_for.md) · approximate · path in the code · [`crates/core/src/not_looked_for.rs:108`](../../../../crates/core/src/not_looked_for.rs#L108)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__build["module build"]
  crate__ikarita_core__join["module join"]:::this
  crate__ikarita_core__merge["module merge"]
  crate__ikarita_core__not_Ulooked_Ufor["module not_looked_for"]
  crate__ikarita_core__run["module run"]
  crate__ikarita_core__served["module served"]
  crate__ikarita_core__build -.-> crate__ikarita_core__join
  crate__ikarita_core__join -.-> crate__ikarita_model
  crate__ikarita_core__join -.-> crate__ikarita_core__merge
  crate__ikarita_core__join -.-> crate__ikarita_core__run
  crate__ikarita_core__join -.-> crate__ikarita_core__served
  crate__ikarita_core__not_Ulooked_Ufor -.-> crate__ikarita_core__join
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
