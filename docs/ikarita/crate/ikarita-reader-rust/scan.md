---
type: Part
title: "module ikarita-reader-rust::scan"
description: "The token scan of a file with a syntax error (04b, \"A file with a syntax error\"): the `mod` items at the top level and inside the braces of a top-level `mod name { … }`, with the attributes directly before them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::scan`

# module `ikarita-reader-rust::scan`

- Kind: module
- Code: [`crates/reader-rust/src/scan.rs`](../../../../crates/reader-rust/src/scan.rs)

## What it does

> The token scan of a file with a syntax error (04b, "A file with a
> syntax error"): the `mod` items at the top level and inside the braces
> of a top-level `mod name { … }`, with the attributes directly before
> them.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line · [`crates/reader-rust/src/scan.rs:13`](../../../../crates/reader-rust/src/scan.rs#L13)
- [module `ikarita-reader-rust::guard`](guard.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:14`](../../../../crates/reader-rust/src/scan.rs#L14)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:15`](../../../../crates/reader-rust/src/scan.rs#L15)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::source`](source.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/source/parse.rs:14`](../../../../crates/reader-rust/src/source/parse.rs#L14)

Indirect: 15 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]
  crate__ikarita_reader_rust__guard["module guard"]
  crate__ikarita_reader_rust__scan["module scan"]:::this
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__scan
  classDef this stroke-width:3px
```
