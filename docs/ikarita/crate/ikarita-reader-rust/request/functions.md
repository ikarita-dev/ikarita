---
type: Part
title: "module ikarita-reader-rust::request::functions"
description: "The functions on the way of an address, with their lines and with the name that a person knows (35a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::functions`

# module `ikarita-reader-rust::request::functions`

- Kind: module
- Code: [`crates/reader-rust/src/request/functions.rs`](../../../../../crates/reader-rust/src/request/functions.rs)

## What it does

> The functions on the way of an address, with their lines and with the name that a person knows (35a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/functions.rs:5`](../../../../../crates/reader-rust/src/request/functions.rs#L5)
- [module `ikarita-reader-rust::request::follow`](follow.md) · approximate · `use` line · [`crates/reader-rust/src/request/functions.rs:7`](../../../../../crates/reader-rust/src/request/functions.rs#L7)

Indirect: 8 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::reach`](reach.md) · approximate · `use` line · [`crates/reader-rust/src/request/reach.rs:9`](../../../../../crates/reader-rust/src/request/reach.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow["module follow"]
  crate__ikarita_reader_rust__request__functions["module functions"]:::this
  crate__ikarita_reader_rust__request__reach["module reach"]
  crate__ikarita_reader_rust__request__functions -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__functions -.-> crate__ikarita_reader_rust__request__follow
  crate__ikarita_reader_rust__request__reach -.-> crate__ikarita_reader_rust__request__functions
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
