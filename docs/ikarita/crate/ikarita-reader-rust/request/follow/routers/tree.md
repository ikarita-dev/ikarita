---
type: Part
title: "module ikarita-reader-rust::request::follow::routers::tree"
description: "The router of a step as a small tree: routes, prefixes and the routers of other functions, with what each call gives them."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-rust`](../../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../../request.md) › [module `ikarita-reader-rust::request::follow`](../../follow.md) › [module `ikarita-reader-rust::request::follow::routers`](../routers.md) › module `ikarita-reader-rust::request::follow::routers::tree`

# module `ikarita-reader-rust::request::follow::routers::tree`

- Kind: module
- Code: [`crates/reader-rust/src/request/follow/routers/tree.rs`](../../../../../../../crates/reader-rust/src/request/follow/routers/tree.rs)

## What it does

> The router of a step as a small tree: routes, prefixes and the routers
> of other functions, with what each call gives them.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::request::outline`](../../outline.md) · approximate · `use` line · [`crates/reader-rust/src/request/follow/routers/tree.rs:6`](../../../../../../../crates/reader-rust/src/request/follow/routers/tree.rs#L6)

## Used by

- [module `ikarita-reader-rust::request::follow::routers::calls`](calls.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/calls.rs:7`](../../../../../../../crates/reader-rust/src/request/follow/routers/calls.rs#L7)
- [module `ikarita-reader-rust::request::follow::routers::list`](list.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/follow/routers/list.rs:9`](../../../../../../../crates/reader-rust/src/request/follow/routers/list.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__follow__routers__calls["module calls"]
  crate__ikarita_reader_rust__request__follow__routers__list["module list"]
  crate__ikarita_reader_rust__request__follow__routers__tree["module tree"]:::this
  crate__ikarita_reader_rust__request__outline["module outline"]:::outside
  crate__ikarita_reader_rust__request__follow__routers__calls -.-> crate__ikarita_reader_rust__request__follow__routers__tree
  crate__ikarita_reader_rust__request__follow__routers__list -.-> crate__ikarita_reader_rust__request__follow__routers__tree
  crate__ikarita_reader_rust__request__follow__routers__tree -.-> crate__ikarita_reader_rust__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
