---
type: Part
title: "module ikarita-reader-rust::attrs"
description: "The attributes that the reader reads (04a, 04b): a `cfg` condition that needs `test`, a test item, the `path` of a module, and the doc attributes of a description."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::attrs`

# module `ikarita-reader-rust::attrs`

- Kind: module
- Code: [`crates/reader-rust/src/attrs.rs`](../../../../crates/reader-rust/src/attrs.rs)

## What it does

> The attributes that the reader reads (04a, 04b): a `cfg` condition
> that needs `test`, a test item, the `path` of a module, and the doc
> attributes of a description.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/code.rs:19`](../../../../crates/reader-rust/src/code.rs#L19)
- [module `ikarita-reader-rust::docs`](docs.md) · approximate · `use` line · [`crates/reader-rust/src/docs.rs:5`](../../../../crates/reader-rust/src/docs.rs#L5)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/patterns/strip.rs:9`](../../../../crates/reader-rust/src/patterns/strip.rs#L9)
- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line · [`crates/reader-rust/src/scan.rs:13`](../../../../crates/reader-rust/src/scan.rs#L13)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/source.rs:12`](../../../../crates/reader-rust/src/source.rs#L12)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]:::this
  crate__ikarita_reader_rust__code["module code"]
  crate__ikarita_reader_rust__docs["module docs"]
  crate__ikarita_reader_rust__patterns["module patterns"]
  crate__ikarita_reader_rust__scan["module scan"]
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__code -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__docs -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__patterns -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__scan -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__attrs
  classDef this stroke-width:3px
```
