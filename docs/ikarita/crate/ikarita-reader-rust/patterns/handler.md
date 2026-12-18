---
type: Part
title: "module ikarita-reader-rust::patterns::handler"
description: "The routes whose handler is a path (04d, D365): the relations step resolves the path, and the route moves from its owner by place to the module of the handler."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::handler`

# module `ikarita-reader-rust::patterns::handler`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/handler.rs`](../../../../../crates/reader-rust/src/patterns/handler.rs)

## What it does

> The routes whose handler is a path (04d, D365): the relations step
> resolves the path, and the route moves from its owner by place to the
> module of the handler.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/handler.rs:7`](../../../../../crates/reader-rust/src/patterns/handler.rs#L7)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/handler.rs:9`](../../../../../crates/reader-rust/src/patterns/handler.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__patterns__handler["module handler"]:::this
  crate__ikarita_reader_rust__patterns__handler -.-> crate__ikarita_model
  crate__ikarita_reader_rust__patterns__handler -.-> crate__ikarita_reader_rust__code
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
