---
type: Part
title: "module ikarita-reader-rust::source::parse"
description: "The parse of one Rust file (04b): the guard, `syn`, the `mod` items, the code of each scope with the budget of paths of the file (04c), or the token scan of a file with a syntax error."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::source`](../source.md) › module `ikarita-reader-rust::source::parse`

# module `ikarita-reader-rust::source::parse`

- Kind: module
- Code: [`crates/reader-rust/src/source/parse.rs`](../../../../../crates/reader-rust/src/source/parse.rs)

## What it does

> The parse of one Rust file (04b): the guard, `syn`, the `mod` items,
> the code of each scope with the budget of paths of the file (04c), or
> the token scan of a file with a syntax error.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/source/parse.rs:12`](../../../../../crates/reader-rust/src/source/parse.rs#L12)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source/parse.rs:13`](../../../../../crates/reader-rust/src/source/parse.rs#L13)
- [module `ikarita-reader-rust::guard`](../guard.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source/parse.rs:14`](../../../../../crates/reader-rust/src/source/parse.rs#L14)
- [module `ikarita-reader-rust::scan`](../scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source/parse.rs:14`](../../../../../crates/reader-rust/src/source/parse.rs#L14)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__guard["module guard"]:::outside
  crate__ikarita_reader_rust__scan["module scan"]:::outside
  crate__ikarita_reader_rust__source__parse["module parse"]:::this
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__scan
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
