---
type: Part
title: "module ikarita-reader-rust::request::outline::body"
description: "The body of one function in the outline (33d, \"How a call is followed\"): its steps, its variables and the patterns that give a variable its value."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::outline`](../outline.md) › module `ikarita-reader-rust::request::outline::body`

# module `ikarita-reader-rust::request::outline::body`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline/body.rs`](../../../../../../crates/reader-rust/src/request/outline/body.rs)

## What it does

> The body of one function in the outline (33d, "How a call is
> followed"): its steps, its variables and the patterns that give a
> variable its value. The value of an expression is the number of its
> step.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:13`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L13)
- [module `ikarita-reader-rust::request::outline::around`](around.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:10`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L10)
- [module `ikarita-reader-rust::request::outline::items`](items.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:11`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L11)
- [module `ikarita-reader-rust::request::words`](../words.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:14`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L14)
- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/body.rs:15`](../../../../../../crates/reader-rust/src/request/outline/body.rs#L15)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/expr.rs:7`](../../../../../../crates/reader-rust/src/request/outline/expr.rs#L7)
- [module `ikarita-reader-rust::request::outline::flow`](flow.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:6`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L6)
- [module `ikarita-reader-rust::request::outline::items`](items.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/outline/items.rs:9`](../../../../../../crates/reader-rust/src/request/outline/items.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__patterns["module patterns"]:::outside
  crate__ikarita_reader_rust__request__outline__around["module around"]
  crate__ikarita_reader_rust__request__outline__body["module body"]:::this
  crate__ikarita_reader_rust__request__outline__expr["module expr"]
  crate__ikarita_reader_rust__request__outline__flow["module flow"]
  crate__ikarita_reader_rust__request__outline__items["module items"]
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__patterns
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__request__outline__items
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__outline__body -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__request__outline__expr -.-> crate__ikarita_reader_rust__request__outline__body
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__request__outline__body
  crate__ikarita_reader_rust__request__outline__items -.-> crate__ikarita_reader_rust__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
