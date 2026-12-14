---
type: Part
title: "module ikarita-reader-rust::patterns::strip"
description: "The syntax tree that the patterns read (04d, \"A pattern does not look inside test items\"): the tree of the file with each test item removed, at each level: the items of the file, of a module written inside it, of an `impl` block, of a trait, and of a block."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::strip`

# module `ikarita-reader-rust::patterns::strip`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/strip.rs`](../../../../../crates/reader-rust/src/patterns/strip.rs)

## What it does

> The syntax tree that the patterns read (04d, "A pattern does not look
> inside test items"): the tree of the file with each test item
> removed, at each level: the items of the file, of a module written
> inside it, of an `impl` block, of a trait, and of a block.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::attrs`](../attrs.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/strip.rs:9`](../../../../../crates/reader-rust/src/patterns/strip.rs#L9)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/strip.rs:10`](../../../../../crates/reader-rust/src/patterns/strip.rs#L10)

## Used by

- [module `ikarita-reader-rust::patterns::unit`](unit.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/unit.rs:10`](../../../../../crates/reader-rust/src/patterns/unit.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__patterns__strip["module strip"]:::this
  crate__ikarita_reader_rust__patterns__unit["module unit"]
  crate__ikarita_reader_rust__patterns__strip -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__patterns__strip -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__patterns__unit -.-> crate__ikarita_reader_rust__patterns__strip
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
