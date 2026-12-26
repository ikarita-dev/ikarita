---
type: Part
title: "module ikarita-reader-rust::request::follow::routers::list"
description: "The routes of a router with their complete paths: each route passes the prefixes of the routers around it."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-rust`](../../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../../request.md) › [module `ikarita-reader-rust::request::follow`](../../follow.md) › [module `ikarita-reader-rust::request::follow::routers`](../routers.md) › module `ikarita-reader-rust::request::follow::routers::list`

# module `ikarita-reader-rust::request::follow::routers::list`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/routers/list.rs`](../../../../../../../crates/reader-rust/src/request/follow/routers/list.rs)

## What it does

> The routes of a router with their complete paths: each route passes the
> prefixes of the routers around it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/list.rs:7`](../../../../../../../crates/reader-rust/src/request/follow/routers/list.rs#L7)
- [module `ikarita-reader-rust::request::follow::routers::tree`](tree.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/list.rs:9`](../../../../../../../crates/reader-rust/src/request/follow/routers/list.rs#L9)
- [module `ikarita-reader-rust::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/list.rs:11`](../../../../../../../crates/reader-rust/src/request/follow/routers/list.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow__routers__list["module list"]:::this
  crate__ikarita_reader_rust__request__follow__routers__tree["module tree"]
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_reader_rust__request__follow__routers__tree
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_reader_rust__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
