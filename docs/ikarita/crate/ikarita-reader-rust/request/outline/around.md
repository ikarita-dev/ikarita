---
type: Part
title: "module ikarita-reader-rust::request::outline::around"
description: "The type, the trait and the type parameters around a function of the outline, and the types as the code writes them (33d)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::outline`](../outline.md) › module `ikarita-reader-rust::request::outline::around`

# module `ikarita-reader-rust::request::outline::around`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline/around.rs`](../../../../../../crates/reader-rust/src/request/outline/around.rs)

## What it does

> The type, the trait and the type parameters around a function of the outline, and the types as the code writes them (33d).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/around.rs:8`](../../../../../../crates/reader-rust/src/request/outline/around.rs#L8)

## Used by

- [module `ikarita-reader-rust::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:10`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L10)
- [module `ikarita-reader-rust::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/expr.rs:6`](../../../../../../crates/reader-rust/src/request/outline/expr.rs#L6)
- [module `ikarita-reader-rust::request::outline::flow`](flow.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:6`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L6)
- [module `ikarita-reader-rust::request::outline::items`](items.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/outline/items.rs:8`](../../../../../../crates/reader-rust/src/request/outline/items.rs#L8)
- [module `ikarita-reader-rust::request::outline::text`](text.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/text.rs:12`](../../../../../../crates/reader-rust/src/request/outline/text.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__outline__around["module around"]:::this
  crate__ikarita_reader_rust__request__outline__body["module body"]
  crate__ikarita_reader_rust__request__outline__expr["module expr"]
  crate__ikarita_reader_rust__request__outline__flow["module flow"]
  crate__ikarita_reader_rust__request__outline__items["module items"]
  crate__ikarita_reader_rust__request__outline__text["module text"]
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__request__outline__around -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__expr -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__items -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__text -.-> crate__ikarita_reader_rust__request__outline__around
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
