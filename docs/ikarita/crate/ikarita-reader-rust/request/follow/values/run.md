---
type: Part
title: "module ikarita-reader-rust::request::follow::values::run"
description: "The steps of one function, one after the other: each one has a value, and it can reach a function, a table or a template."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-rust`](../../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../../request.md) › [module `ikarita-reader-rust::request::follow`](../../follow.md) › [module `ikarita-reader-rust::request::follow::values`](../values.md) › module `ikarita-reader-rust::request::follow::values::run`

# module `ikarita-reader-rust::request::follow::values::run`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/values/run.rs`](../../../../../../../crates/reader-rust/src/request/follow/values/run.rs)

## What it does

> The steps of one function, one after the other: each one has a value,
> and it can reach a function, a table or a template.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/request/follow/values/run.rs:4`](../../../../../../../crates/reader-rust/src/request/follow/values/run.rs#L4)
- [module `ikarita-reader-rust::request::follow::names`](../names.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/values/run.rs:7`](../../../../../../../crates/reader-rust/src/request/follow/values/run.rs#L7)
- [module `ikarita-reader-rust::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/values/run.rs:8`](../../../../../../../crates/reader-rust/src/request/follow/values/run.rs#L8)
- [module `ikarita-reader-rust::request::sql`](../../sql.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values/run.rs:9`](../../../../../../../crates/reader-rust/src/request/follow/values/run.rs#L9)
- [module `ikarita-reader-rust::request::words`](../../words.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values/run.rs:10`](../../../../../../../crates/reader-rust/src/request/follow/values/run.rs#L10)

## Used by

- [module `ikarita-reader-rust::request::follow::values::constants`](constants.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values/constants.rs:6`](../../../../../../../crates/reader-rust/src/request/follow/values/constants.rs#L6)
- [module `ikarita-reader-rust::request::follow::values::queries`](queries.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values/queries.rs:9`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow__names["module names"]:::outside
  crate__ikarita_reader_rust__request__follow__values__constants["module constants"]
  crate__ikarita_reader_rust__request__follow__values__queries["module queries"]
  crate__ikarita_reader_rust__request__follow__values__run["module run"]:::this
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__sql["module sql"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__request__follow__values__constants -.-> crate__ikarita_reader_rust__request__follow__values__run
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__follow__values__run
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__sql
  crate__ikarita_reader_rust__request__follow__values__run -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
