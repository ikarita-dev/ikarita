---
type: Part
title: "module ikarita-reader-rust::request::schema"
description: "The tables that the repository makes, with the place of each one (33d, 36b)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::schema`

# module `ikarita-reader-rust::request::schema`

- Kind: module
- Code: [`crates/reader-rust/src/request/schema.rs`](../../../../../crates/reader-rust/src/request/schema.rs)

## What it does

> The tables that the repository makes, with the place of each one (33d, 36b).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/request/schema.rs:6`](../../../../../crates/reader-rust/src/request/schema.rs#L6)
- [module `ikarita-reader-rust::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/schema.rs:9`](../../../../../crates/reader-rust/src/request/schema.rs#L9)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__outline["module outline"]
  crate__ikarita_reader_rust__request__schema["module schema"]:::this
  crate__ikarita_reader_rust__request__schema -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__schema -.-> crate__ikarita_reader_rust__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
