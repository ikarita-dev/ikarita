---
type: Part
title: "module ikarita-core::request::work::types"
description: "The code that only names a type or an error of a library (33i)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::types`

# module `ikarita-core::request::work::types`

- Kind: module
- Code: [`crates/core/src/request/work/types.rs`](../../../../../../crates/core/src/request/work/types.rs)

## What it does

> The code that only names a type or an error of a library (33i).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/types.rs:5`](../../../../../../crates/core/src/request/work/types.rs#L5)
- [module `ikarita-core::run`](../../run.md) · approximate · `use` line · [`crates/core/src/request/work/types.rs:7`](../../../../../../crates/core/src/request/work/types.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__work__types["module types"]:::this
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__request__work__types -.-> crate__ikarita_model
  crate__ikarita_core__request__work__types -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
