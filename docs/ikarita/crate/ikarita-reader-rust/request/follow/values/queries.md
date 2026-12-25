---
type: Part
title: "module ikarita-reader-rust::request::follow::values::queries"
description: "The queries whose text the code of a function does not say (35a): a person must know that the tables of an address can miss one."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-rust`](../../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../../request.md) › [module `ikarita-reader-rust::request::follow`](../../follow.md) › [module `ikarita-reader-rust::request::follow::values`](../values.md) › module `ikarita-reader-rust::request::follow::values::queries`

# module `ikarita-reader-rust::request::follow::values::queries`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/values/queries.rs`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs)

## What it does

> The queries whose text the code of a function does not say (35a): a
> person must know that the tables of an address can miss one. A function
> that gets the text from its caller leaves the question to the caller.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/values/queries.rs:7`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs#L7)
- [module `ikarita-reader-rust::request::follow::names`](../names.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/values/queries.rs:10`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs#L10)
- [module `ikarita-reader-rust::request::follow::values::run`](run.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values/queries.rs:9`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs#L9)
- [module `ikarita-reader-rust::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/values/queries.rs:11`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs#L11)
- [module `ikarita-reader-rust::request::words`](../../words.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/values/queries.rs:12`](../../../../../../../crates/reader-rust/src/request/follow/values/queries.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow__names["module names"]:::outside
  crate__ikarita_reader_rust__request__follow__values__queries["module queries"]:::this
  crate__ikarita_reader_rust__request__follow__values__run["module run"]
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__follow__names
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__follow__values__run
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__values__queries -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
