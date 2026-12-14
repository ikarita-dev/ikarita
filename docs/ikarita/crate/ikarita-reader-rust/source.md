---
type: Part
title: "module ikarita-reader-rust::source"
description: "The Rust files of a tree as the module walk needs them (04b): the `mod` items of each file, from `syn`, or from the token scan of a file with a syntax error."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::source`

# module `ikarita-reader-rust::source`

- Kind: module
- Code: [`crates/reader-rust/src/source.rs`](../../../../crates/reader-rust/src/source.rs)

## What it does

> The Rust files of a tree as the module walk needs them (04b): the
> `mod` items of each file, from `syn`, or from the token scan of a file
> with a syntax error. Each file is read and parsed one time.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:14`](../../../../crates/reader-rust/src/source.rs#L14)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:15`](../../../../crates/reader-rust/src/source.rs#L15)
- [module `ikarita-reader-rust::guard`](guard.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source.rs:17`](../../../../crates/reader-rust/src/source.rs#L17)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source.rs:16`](../../../../crates/reader-rust/src/source.rs#L16)
- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source.rs:17`](../../../../crates/reader-rust/src/source.rs#L17)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line · [`crates/reader-rust/src/code.rs:17`](../../../../crates/reader-rust/src/code.rs#L17)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:14`](../../../../crates/reader-rust/src/parts.rs#L14)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line, and 5 relations of parts inside · [`crates/reader-rust/src/patterns.rs:24`](../../../../crates/reader-rust/src/patterns.rs#L24)
- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:15`](../../../../crates/reader-rust/src/scan.rs#L15)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line · [`crates/reader-rust/src/walk.rs:17`](../../../../crates/reader-rust/src/walk.rs#L17)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]
  crate__ikarita_reader_rust__code["module code"]
  crate__ikarita_reader_rust__guard["module guard"]
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__patterns["module patterns"]
  crate__ikarita_reader_rust__scan["module scan"]
  crate__ikarita_reader_rust__source["module source"]:::this
  crate__ikarita_reader_rust__walk["module walk"]
  crate__ikarita_reader_rust__code -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__patterns -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__patterns
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__scan
  crate__ikarita_reader_rust__walk -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
```
