---
type: Part
title: "module ikarita-core::request::data"
description: "The tables of the models and the words outside an App in the picture of a request (33f): the names on the box of the models, their number on the database, and what the App does with each service."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-core`](../../ikarita-core.md) › [module `ikarita-core::request`](../request.md) › module `ikarita-core::request::data`

# module `ikarita-core::request::data`

- Kind: module
- Code: [`crates/core/src/request/data.rs`](../../../../../crates/core/src/request/data.rs)

## What it does

> The tables of the models and the words outside an App in the picture of a
> request (33f): the names on the box of the models, their number on the
> database, and what the App does with each service.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/core/src/request/data.rs:8`](../../../../../crates/core/src/request/data.rs#L8)
- [module `ikarita-core::flow`](../flow.md) · approximate · `use` line · [`crates/core/src/request/data.rs:11`](../../../../../crates/core/src/request/data.rs#L11)
- [module `ikarita-core::levels`](../levels.md) · approximate · `use` line, path in the code · [`crates/core/src/request/data.rs:12`](../../../../../crates/core/src/request/data.rs#L12)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · path in the code · [`crates/core/src/request/data.rs:125`](../../../../../crates/core/src/request/data.rs#L125)
- [module `ikarita-core::run`](../run.md) · approximate · `use` line · [`crates/core/src/request/data.rs:13`](../../../../../crates/core/src/request/data.rs#L13)

## Used by

- [module `ikarita-core::request::level`](level.md) · approximate · `use` line, path in the code · [`crates/core/src/request/level.rs:14`](../../../../../crates/core/src/request/level.rs#L14)
- [module `ikarita-core::request::numbers`](numbers.md) · approximate · path in the code · [`crates/core/src/request/numbers.rs:178`](../../../../../crates/core/src/request/numbers.rs#L178)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_core__flow["module flow"]:::outside
  crate__ikarita_core__levels["module levels"]:::outside
  crate__ikarita_core__request__data["module data"]:::this
  crate__ikarita_core__request__level["module level"]
  crate__ikarita_core__request__numbers["module numbers"]
  crate__ikarita_core__run["module run"]:::outside
  crate__ikarita_core__request__data -.-> crate__ikarita_model
  crate__ikarita_core__request__data -.-> crate__ikarita_core__flow
  crate__ikarita_core__request__data -.-> crate__ikarita_core__levels
  crate__ikarita_core__request__data -.-> crate__ikarita_core__request__numbers
  crate__ikarita_core__request__data -.-> crate__ikarita_core__run
  crate__ikarita_core__request__level -.-> crate__ikarita_core__request__data
  crate__ikarita_core__request__numbers -.-> crate__ikarita_core__request__data
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
