---
type: Part
title: "module ikarita-core::request::work::ways"
description: "Where the requests come in and the files that they pass, in an App whose folders have no fixed names (33c): for the picture inside its folders."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-core`](../../../ikarita-core.md) › [module `ikarita-core::request`](../../request.md) › [module `ikarita-core::request::work`](../work.md) › module `ikarita-core::request::work::ways`

# module `ikarita-core::request::work::ways`

- Kind: module
- Code: [`crates/core/src/request/work/ways.rs`](../../../../../../crates/core/src/request/work/ways.rs)

## What it does

> Where the requests come in and the files that they pass, in an App whose folders have no fixed names (33c): for the picture inside its folders.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/core/src/request/work/ways.rs:5`](../../../../../../crates/core/src/request/work/ways.rs#L5)
- [module `ikarita-core::flow`](../../flow.md) · approximate · `use` line · [`crates/core/src/request/work/ways.rs:7`](../../../../../../crates/core/src/request/work/ways.rs#L7)
- [module `ikarita-core::run`](../../run.md) · approximate · `use` line · [`crates/core/src/request/work/ways.rs:8`](../../../../../../crates/core/src/request/work/ways.rs#L8)

## Used by

- [module `ikarita-core::request::work::made`](made.md) · approximate · `use` line, path in the code · [`crates/core/src/request/work/made.rs:8`](../../../../../../crates/core/src/request/work/made.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__request__work__made["module made"]
  crate__ikarita_core__request__work__ways["module ways"]:::this
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__request__work__made -.-> crate__ikarita_core__request__work__ways
  crate__ikarita_core__request__work__ways -.-> crate__ikarita_model
  crate__ikarita_core__request__work__ways -.-> crate__ikarita_core__flow
  crate__ikarita_core__request__work__ways -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
