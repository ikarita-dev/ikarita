---
type: Part
title: "module ikarita-reader-rust::request::follow::routers::calls"
description: "The router that a call gives: the one of a function, or the one of a method of a trait, whose type the call around it says."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-rust`](../../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../../request.md) › [module `ikarita-reader-rust::request::follow`](../../follow.md) › [module `ikarita-reader-rust::request::follow::routers`](../routers.md) › module `ikarita-reader-rust::request::follow::routers::calls`

# module `ikarita-reader-rust::request::follow::routers::calls`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/routers/calls.rs`](../../../../../../../crates/reader-rust/src/request/follow/routers/calls.rs)

## What it does

> The router that a call gives: the one of a function, or the one of a
> method of a trait, whose type the call around it says.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::request::follow::routers::tree`](tree.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/calls.rs:7`](../../../../../../../crates/reader-rust/src/request/follow/routers/calls.rs#L7)
- [module `ikarita-reader-rust::request::follow::values`](../values.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/calls.rs:8`](../../../../../../../crates/reader-rust/src/request/follow/routers/calls.rs#L8)
- [module `ikarita-reader-rust::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/calls.rs:9`](../../../../../../../crates/reader-rust/src/request/follow/routers/calls.rs#L9)
- [module `ikarita-reader-rust::request::words`](../../words.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/routers/calls.rs:10`](../../../../../../../crates/reader-rust/src/request/follow/routers/calls.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__follow__routers__calls["module calls"]:::this
  crate__ikarita_reader_rust__request__follow__routers__tree["module tree"]
  crate__ikarita_reader_rust__request__follow__values["module values"]:::outside
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__follow__routers__tree
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__follow__values
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__outline
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
