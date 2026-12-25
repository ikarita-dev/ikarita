---
type: Part
title: "module ikarita-reader-rust::request::way_limits"
description: "What the way of an address of a Rust app does not follow (35a): the card of each address says it, also when the map found no gap."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::way_limits`

# module `ikarita-reader-rust::request::way_limits`

- Kind: module
- Code: [`crates/reader-rust/src/request/way_limits.rs`](../../../../../crates/reader-rust/src/request/way_limits.rs)

## What it does

> What the way of an address of a Rust app does not follow (35a): the card of each address says it, also when the map found no gap.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/request/way_limits.rs:5`](../../../../../crates/reader-rust/src/request/way_limits.rs#L5)
- [module `ikarita-reader-rust::crates`](../crates.md) · approximate · `use` line · [`crates/reader-rust/src/request/way_limits.rs:9`](../../../../../crates/reader-rust/src/request/way_limits.rs#L9)
- [module `ikarita-reader-rust::request::words`](words.md) · approximate · `use` line · [`crates/reader-rust/src/request/way_limits.rs:8`](../../../../../crates/reader-rust/src/request/way_limits.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]:::outside
  crate__ikarita_reader_rust__request__way_Ulimits["module way_limits"]:::this
  crate__ikarita_reader_rust__request__words["module words"]
  crate__ikarita_reader_rust__request__way_Ulimits -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__way_Ulimits -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__request__way_Ulimits -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
