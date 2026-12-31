---
type: Part
title: "module ikarita-core::request::work::made"
description: "The work of the files, made from the facts of the readers (33i)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::made`

# module `ikarita-core::request::work::made`

- Kind: module
- Code: [`crates/core/src/request/work/made.rs`](../../../../../../crates/core/src/request/work/made.rs)

## What it does

> The work of the files, made from the facts of the readers (33i).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/made.rs:6`](../../../../../../crates/core/src/request/work/made.rs#L6)
- [module `ikarita-core::request::work::ways`](ways.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/made.rs:8`](../../../../../../crates/core/src/request/work/made.rs#L8)
- [module `ikarita-core::run`](../../run.md) · approximate · `use` line · [`crates/core/src/request/work/made.rs:9`](../../../../../../crates/core/src/request/work/made.rs#L9)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__request__work__made["module made"]:::this
  crate__ikarita_core__request__work__ways["module ways"]
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__request__work__made -.-> crate__ikarita_model
  crate__ikarita_core__request__work__made -.-> crate__ikarita_core__request__work__ways
  crate__ikarita_core__request__work__made -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
