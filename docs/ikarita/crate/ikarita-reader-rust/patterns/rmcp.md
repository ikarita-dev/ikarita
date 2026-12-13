---
type: Part
title: "module ikarita-reader-rust::patterns::rmcp"
description: "The pattern `rmcp-tool` (04d, \"rmcp tools\"): a function, free or in an `impl` block, with the attribute `#[tool]` or `#[rmcp::tool]`, with or with no arguments."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::rmcp`

# module `ikarita-reader-rust::patterns::rmcp`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/rmcp.rs`](../../../../../crates/reader-rust/src/patterns/rmcp.rs)

## What it does

> The pattern `rmcp-tool` (04d, "rmcp tools"): a function, free or in an
> `impl` block, with the attribute `#[tool]` or `#[rmcp::tool]`, with or
> with no arguments.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/rmcp.rs:8`](../../../../../crates/reader-rust/src/patterns/rmcp.rs#L8)
- [module `ikarita-reader-rust::patterns::syntax`](syntax.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/patterns/rmcp.rs:10`](../../../../../crates/reader-rust/src/patterns/rmcp.rs#L10)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/rmcp.rs:12`](../../../../../crates/reader-rust/src/patterns/rmcp.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__patterns__rmcp["module rmcp"]:::this
  crate__ikarita_reader_rust__patterns__syntax["module syntax"]
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__patterns__rmcp -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__rmcp -.-> crate__ikarita_reader_rust__patterns__syntax
  crate__ikarita_reader_rust__patterns__rmcp -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
