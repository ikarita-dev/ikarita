---
type: Part
title: "module ikarita-reader-rust::patterns::unit"
description: "The unit of a Rust pattern (03c, 04d): one crate."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::patterns`](../patterns.md) › module `ikarita-reader-rust::patterns::unit`

# module `ikarita-reader-rust::patterns::unit`

- Kind: module
- Code: [`crates/reader-rust/src/patterns/unit.rs`](../../../../../crates/reader-rust/src/patterns/unit.rs)

## What it does

> The unit of a Rust pattern (03c, 04d): one crate. Each file of the unit
> gives what each pattern takes from it: the summaries that the reader
> took while it held the syntax tree of the file for the walk, or else
> summaries from a tree parsed one more time and dropped at once. So the
> patterns keep no syntax tree (04b, "The memory of the reader").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::patterns::strip`](strip.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/unit.rs:10`](../../../../../crates/reader-rust/src/patterns/unit.rs#L10)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/unit.rs:12`](../../../../../crates/reader-rust/src/patterns/unit.rs#L12)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__patterns__strip["module strip"]
  crate__ikarita_reader_rust__patterns__unit["module unit"]:::this
  crate__ikarita_reader_rust__source["module source"]:::outside
  crate__ikarita_reader_rust__patterns__unit -.-> crate__ikarita_reader_rust__patterns__strip
  crate__ikarita_reader_rust__patterns__unit -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
