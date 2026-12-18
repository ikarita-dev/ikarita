---
type: Part
title: "module ikarita-reader-rust::code::expand"
description: "The expansion of a `use` tree into its paths (04c)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../code.md) › module `ikarita-reader-rust::code::expand`

# module `ikarita-reader-rust::code::expand`

- Kind: module
- Code: [`crates/reader-rust/src/code/expand.rs`](../../../../../crates/reader-rust/src/code/expand.rs)

## What it does

> The expansion of a `use` tree into its paths (04c).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code/expand.rs:6`](../../../../../crates/reader-rust/src/code/expand.rs#L6)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · `use` line · [`crates/reader-rust/src/code/expand.rs:7`](../../../../../crates/reader-rust/src/code/expand.rs#L7)

## Used by

- [module `ikarita-reader-rust::patterns`](../patterns.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/patterns/tauri.rs:12`](../../../../../crates/reader-rust/src/patterns/tauri.rs#L12)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code__expand["module expand"]:::this
  crate__ikarita_reader_rust__patterns["module patterns"]:::outside
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__code__expand -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code__expand -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__patterns -.-> crate__ikarita_reader_rust__code__expand
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
