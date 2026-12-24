---
type: Part
title: "module ikarita-core::request::join"
description: "The parts of a request that two readers know together (33b): the folder of the templates goes into the folder that another reader made, and a page of another reader gets its line and its station."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::join`

# module `ikarita-core::request::join`

- Kind: module
- Code: [`crates/core/src/request/join.rs`](../../../../../crates/core/src/request/join.rs)

## What it does

> The parts of a request that two readers know together (33b): the folder
> of the templates goes into the folder that another reader made, and a
> page of another reader gets its line and its station.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/join.rs:8`](../../../../../crates/core/src/request/join.rs#L8)
- [module `ikarita-core::merge`](../merge.md) · approximate · `use` line · [`crates/core/src/request/join.rs:11`](../../../../../crates/core/src/request/join.rs#L11)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/request/join.rs:12`](../../../../../crates/core/src/request/join.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__merge["module merge"]:::outside
  crate__ikarita_core__request__join["module join"]:::this
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__request__join -.-> crate__ikarita_model
  crate__ikarita_core__request__join -.-> crate__ikarita_core__merge
  crate__ikarita_core__request__join -.-> crate__ikarita_core__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
