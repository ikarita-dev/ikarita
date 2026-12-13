---
type: Part
title: "module ikarita-reader-rust::patterns::askama"
description: "The pattern `askama-template` (04d, \"Askama templates as pages\"): a struct or an enum with `Template` in its derive list and an attribute `#[template(...)]` with `path = \"<literal>\"`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::askama`

# module `ikarita-reader-rust::patterns::askama`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/askama.rs`](../../../../../crates/reader-rust/src/patterns/askama.rs)

## What it does

> The pattern `askama-template` (04d, "Askama templates as pages"): a
> struct or an enum with `Template` in its derive list and an attribute
> `#[template(...)]` with `path = "<literal>"`. It gives pages (D33).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/askama.rs:8`](../../../../../crates/reader-rust/src/patterns/askama.rs#L8)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/askama.rs:10`](../../../../../crates/reader-rust/src/patterns/askama.rs#L10)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__patterns__askama["module askama"]:::this
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__patterns__askama -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__askama -.-> crate__ikarita_reader_rust__patterns__syntax
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
