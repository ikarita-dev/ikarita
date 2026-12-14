---
type: Part
title: "module ikarita-reader-rust::patterns::axum"
description: "The pattern `axum-route` (04d, \"Axum routes\"): each method call `.route(<path>, <method router>)`, with the prefixes of the `.nest` calls around it in the same expression."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::axum`

# module `ikarita-reader-rust::patterns::axum`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/axum.rs`](../../../../../crates/reader-rust/src/patterns/axum.rs)

## What it does

> The pattern `axum-route` (04d, "Axum routes"): each method call
> `.route(<path>, <method router>)`, with the prefixes of the `.nest`
> calls around it in the same expression.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/axum.rs:8`](../../../../../crates/reader-rust/src/patterns/axum.rs#L8)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/axum.rs:10`](../../../../../crates/reader-rust/src/patterns/axum.rs#L10)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](../entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:59`](../../../../../crates/reader-rust/src/entries.rs#L59)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__entries["module entries"]:::outside
  crate__ikarita_reader_rust__patterns__axum["module axum"]:::this
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__patterns__axum
  crate__ikarita_reader_rust__patterns__axum -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__axum -.-> crate__ikarita_reader_rust__patterns__syntax
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
