---
type: Part
title: "module ikarita-reader-rust::docs"
description: "One text from a set of doc attributes (04b, \"Descriptions\"): the lines of the values, the stars of a block comment, the common indent, and the blank lines at the start and the end."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::docs`

# module `ikarita-reader-rust::docs`

- Kind: module
- Code: [`crates/reader-rust/src/docs.rs`](../../../../crates/reader-rust/src/docs.rs)

## What it does

> One text from a set of doc attributes (04b, "Descriptions"): the
> lines of the values, the stars of a block comment, the common indent,
> and the blank lines at the start and the end.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/docs.rs:6`](../../../../crates/reader-rust/src/docs.rs#L6)
- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line · [`crates/reader-rust/src/docs.rs:5`](../../../../crates/reader-rust/src/docs.rs#L5)

## Used by

- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:11`](../../../../crates/reader-rust/src/parts.rs#L11)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line · [`crates/reader-rust/src/walk.rs:14`](../../../../crates/reader-rust/src/walk.rs#L14)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__attrs["module attrs"]
  crate__ikarita_reader_rust__docs["module docs"]:::this
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__walk["module walk"]
  crate__ikarita_reader_rust__docs -.-> crate__ikarita_model
  crate__ikarita_reader_rust__docs -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__docs
  crate__ikarita_reader_rust__walk -.-> crate__ikarita_reader_rust__docs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
