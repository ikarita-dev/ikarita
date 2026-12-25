---
type: Part
title: "module ikarita-reader-rust::request::reach"
description: "What a request can reach from its handler (33d): the functions, and the tables and the templates of each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::reach`

# module `ikarita-reader-rust::request::reach`

- Kind: module
- Code: [`crates/reader-rust/src/request/reach.rs`](../../../../../crates/reader-rust/src/request/reach.rs)

## What it does

> What a request can reach from its handler (33d): the functions, and
> the tables and the templates of each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/reach.rs:6`](../../../../../crates/reader-rust/src/request/reach.rs#L6)
- [module `ikarita-reader-rust::request::follow`](follow.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/reach.rs:8`](../../../../../crates/reader-rust/src/request/reach.rs#L8)
- [module `ikarita-reader-rust::request::functions`](functions.md) · approximate · `use` line · [`crates/reader-rust/src/request/reach.rs:9`](../../../../../crates/reader-rust/src/request/reach.rs#L9)
- [module `ikarita-reader-rust::request::words`](words.md) · approximate · `use` line · [`crates/reader-rust/src/request/reach.rs:10`](../../../../../crates/reader-rust/src/request/reach.rs#L10)

Indirect: 7 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow["module follow"]
  crate__ikarita_reader_rust__request__functions["module functions"]
  crate__ikarita_reader_rust__request__reach["module reach"]:::this
  crate__ikarita_reader_rust__request__words["module words"]
  crate__ikarita_reader_rust__request__reach -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__reach -.-> crate__ikarita_reader_rust__request__follow
  crate__ikarita_reader_rust__request__reach -.-> crate__ikarita_reader_rust__request__functions
  crate__ikarita_reader_rust__request__reach -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
