---
type: Part
title: "module ikarita-reader-rust::request::outline::macros"
description: "The macros of the outline (33d, \"How a call is followed\"): what a `macro_rules!` item holds, and the calls inside a macro call whose tokens are no Rust expressions."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::outline`](../outline.md) › module `ikarita-reader-rust::request::outline::macros`

# module `ikarita-reader-rust::request::outline::macros`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline/macros.rs`](../../../../../../crates/reader-rust/src/request/outline/macros.rs)

## What it does

> The macros of the outline (33d, "How a call is followed"): what a
> `macro_rules!` item holds, and the calls inside a macro call whose
> tokens are no Rust expressions.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/macros.rs:10`](../../../../../../crates/reader-rust/src/request/outline/macros.rs#L10)
- [module `ikarita-reader-rust::request::outline::text`](text.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/macros.rs:8`](../../../../../../crates/reader-rust/src/request/outline/macros.rs#L8)
- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/macros.rs:11`](../../../../../../crates/reader-rust/src/request/outline/macros.rs#L11)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/expr.rs:8`](../../../../../../crates/reader-rust/src/request/outline/expr.rs#L8)
- [module `ikarita-reader-rust::request::outline::items`](items.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/items.rs:12`](../../../../../../crates/reader-rust/src/request/outline/items.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__patterns["module patterns"]:::outside
  crate__ikarita_reader_rust__request__outline__expr["module expr"]
  crate__ikarita_reader_rust__request__outline__items["module items"]
  crate__ikarita_reader_rust__request__outline__macros["module macros"]:::this
  crate__ikarita_reader_rust__request__outline__text["module text"]
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__request__outline__expr -.-> crate__ikarita_reader_rust__request__outline__macros
  crate__ikarita_reader_rust__request__outline__items -.-> crate__ikarita_reader_rust__request__outline__macros
  crate__ikarita_reader_rust__request__outline__macros -.-> crate__ikarita_reader_rust__patterns
  crate__ikarita_reader_rust__request__outline__macros -.-> crate__ikarita_reader_rust__request__outline__text
  crate__ikarita_reader_rust__request__outline__macros -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
