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

> The unit of a Rust pattern (03c, 04d): one crate. Its files give their
> syntax trees one at a time: a tree that the reader kept from the walk
> of the modules, or else a tree parsed again from the file and dropped
> after its visit. So the memory of the patterns depends on the largest
> file, not on the sum of the files (04b, "The memory of the reader").

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::patterns::strip`](strip.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/unit.rs:10`](../../../../../crates/reader-rust/src/patterns/unit.rs#L10)
- [module `ikarita-reader-rust::source`](../source.md) · approximate · `use` line · [`crates/reader-rust/src/patterns/unit.rs:11`](../../../../../crates/reader-rust/src/patterns/unit.rs#L11)

Indirect: 2 more parts, through the parts above.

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
