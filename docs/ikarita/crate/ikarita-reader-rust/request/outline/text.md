---
type: Part
title: "module ikarita-reader-rust::request::outline::text"
description: "The fixed texts of the code (33d, \"The tables\"): a string, `concat!`, `format!` and a sum of strings, with a hole for each part that the reader does not know, and with the names of the constants in it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../../request.md) › [module `ikarita-reader-rust::request::outline`](../outline.md) › module `ikarita-reader-rust::request::outline::text`

# module `ikarita-reader-rust::request::outline::text`

- Kind: module
- Code: [`crates/reader-rust/src/request/outline/text.rs`](../../../../../../crates/reader-rust/src/request/outline/text.rs)

## What it does

> The fixed texts of the code (33d, "The tables"): a string, `concat!`,
> `format!` and a sum of strings, with a hole for each part that the
> reader does not know, and with the names of the constants in it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/request/outline/text.rs:5`](../../../../../../crates/reader-rust/src/request/outline/text.rs#L5)
- [module `ikarita-reader-rust::request::outline::around`](around.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/text.rs:12`](../../../../../../crates/reader-rust/src/request/outline/text.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-rust::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/expr.rs:9`](../../../../../../crates/reader-rust/src/request/outline/expr.rs#L9)
- [module `ikarita-reader-rust::request::outline::flow`](flow.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/flow.rs:8`](../../../../../../crates/reader-rust/src/request/outline/flow.rs#L8)
- [module `ikarita-reader-rust::request::outline::items`](items.md) · approximate · `use` line · [`crates/reader-rust/src/request/outline/items.rs:11`](../../../../../../crates/reader-rust/src/request/outline/items.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__outline__around["module around"]
  crate__ikarita_reader_rust__request__outline__expr["module expr"]
  crate__ikarita_reader_rust__request__outline__flow["module flow"]
  crate__ikarita_reader_rust__request__outline__items["module items"]
  crate__ikarita_reader_rust__request__outline__text["module text"]:::this
  crate__ikarita_reader_rust__request__outline__expr -.-> crate__ikarita_reader_rust__request__outline__text
  crate__ikarita_reader_rust__request__outline__flow -.-> crate__ikarita_reader_rust__request__outline__text
  crate__ikarita_reader_rust__request__outline__items -.-> crate__ikarita_reader_rust__request__outline__text
  crate__ikarita_reader_rust__request__outline__text -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__outline__text -.-> crate__ikarita_reader_rust__request__outline__around
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
