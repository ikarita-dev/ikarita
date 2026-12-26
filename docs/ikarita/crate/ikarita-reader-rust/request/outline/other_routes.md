---
type: Part
title: "module ikarita-reader-rust::request::outline::other_routes"
description: "The route calls of axum that the reader does not know (33d, \"The routes\"): the map must say that an address can be missing."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::outline`](../outline.md) › module `ikarita-reader-rust::request::outline::other_routes`

# module `ikarita-reader-rust::request::outline::other_routes`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline/other_routes.rs`](../../../../../../crates/reader-rust/src/request/outline/other_routes.rs)

## What it does

> The route calls of axum that the reader does not know (33d, "The routes"): the map must say that an address can be missing.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::request::outline::around`](around.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/other_routes.rs:5`](../../../../../../crates/reader-rust/src/request/outline/other_routes.rs#L5)
- [module `ikarita-reader-rust::request::outline::text`](text.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/other_routes.rs:6`](../../../../../../crates/reader-rust/src/request/outline/other_routes.rs#L6)
- [module `ikarita-reader-rust::request::words`](../words.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/other_routes.rs:8`](../../../../../../crates/reader-rust/src/request/outline/other_routes.rs#L8)
- [module `ikarita-reader-rust::source`](../../source.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/other_routes.rs:9`](../../../../../../crates/reader-rust/src/request/outline/other_routes.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/expr.rs:9`](../../../../../../crates/reader-rust/src/request/outline/expr.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__request__outline__around["module around"]
  crate__ikarita_reader_rust__request__outline__expr["module expr"]
  crate__ikarita_reader_rust__request__outline__other_Uroutes["module other_routes"]:::this
  crate__ikarita_reader_rust__request__outline__text["module text"]
  crate__ikarita_reader_rust__request__words["module words"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__request__outline__expr -.-> crate__ikarita_reader_rust__request__outline__other_Uroutes
  crate__ikarita_reader_rust__request__outline__other_Uroutes -.-> crate__ikarita_reader_rust__request__outline__around
  crate__ikarita_reader_rust__request__outline__other_Uroutes -.-> crate__ikarita_reader_rust__request__outline__text
  crate__ikarita_reader_rust__request__outline__other_Uroutes -.-> crate__ikarita_reader_rust__request__words
  crate__ikarita_reader_rust__request__outline__other_Uroutes -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
