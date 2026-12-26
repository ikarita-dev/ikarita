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

- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/source.rs:12`](../../../../crates/reader-rust/src/source.rs#L12)
- [module `ikarita-reader-rust::child`](child.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:13`](../../../../crates/reader-rust/src/source.rs#L13)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/source.rs:14`](../../../../crates/reader-rust/src/source.rs#L14)
- [module `ikarita-reader-rust::guard`](guard.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/source/parse.rs:14`](../../../../crates/reader-rust/src/source/parse.rs#L14)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/source.rs:15`](../../../../crates/reader-rust/src/source.rs#L15)
- [module `ikarita-reader-rust::request`](request.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:16`](../../../../crates/reader-rust/src/source.rs#L16)
- [module `ikarita-reader-rust::scan`](scan.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/source/parse.rs:14`](../../../../crates/reader-rust/src/source/parse.rs#L14)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::child`](child.md) · approximate · `use` line · [`crates/reader-rust/src/child.rs:16`](../../../../crates/reader-rust/src/child.rs#L16)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/code.rs:18`](../../../../crates/reader-rust/src/code.rs#L18)
- [module `ikarita-reader-rust::comments`](comments.md) · approximate · `use` line · [`crates/reader-rust/src/comments.rs:11`](../../../../crates/reader-rust/src/comments.rs#L11)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:17`](../../../../crates/reader-rust/src/parts.rs#L17)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line, and 4 relations of parts inside · [`crates/reader-rust/src/patterns.rs:27`](../../../../crates/reader-rust/src/patterns.rs#L27)
- [module `ikarita-reader-rust::request`](request.md) · approximate · 6 relations of parts inside · [`crates/reader-rust/src/request/outline/around.rs:8`](../../../../crates/reader-rust/src/request/outline/around.rs#L8)
- [module `ikarita-reader-rust::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/scan.rs:15`](../../../../crates/reader-rust/src/scan.rs#L15)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line · [`crates/reader-rust/src/walk.rs:17`](../../../../crates/reader-rust/src/walk.rs#L17)

Indirect: 8 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 4 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_rust__attrs["module attrs"]:::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__guard["module guard"]:::outside
  crate__ikarita_reader_rust__scan["module scan"]:::outside
  subgraph crate__ikarita_reader_rust__source ["module source"]
    crate__ikarita_reader_rust__source__parse["module parse"]
  end
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__source__parse -.-> crate__ikarita_reader_rust__scan
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::source::parse`](source/parse.md) · The parse of one Rust file (04b): the guard, `syn`, the `mod` items, the code of each scope with the budget of paths of the file (04c), or the token scan of a file with a syntax error. · uses 4, used by 0
