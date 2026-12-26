---
type: Part
title: "module ikarita-reader-rust::kinds"
description: "The kinds of the parts of the Rust reader (02a, D204): the role and the word of each."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::kinds`

# module `ikarita-reader-rust::kinds`

- Kind: module
- Code: [`crates/reader-rust/src/kinds.rs`](../../../../crates/reader-rust/src/kinds.rs)

## What it does

> The kinds of the parts of the Rust reader (02a, D204): the role and the
> word of each.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/kinds.rs:4`](../../../../crates/reader-rust/src/kinds.rs#L4)

## Used by

- [module `ikarita-reader-rust::merge`](merge.md) · approximate · `use` line · [`crates/reader-rust/src/merge.rs:10`](../../../../crates/reader-rust/src/merge.rs#L10)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:13`](../../../../crates/reader-rust/src/parts.rs#L13)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__kinds["module kinds"]:::this
  crate__ikarita_reader_rust__merge["module merge"]
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__kinds -.-> crate__ikarita_model
  crate__ikarita_reader_rust__merge -.-> crate__ikarita_reader_rust__kinds
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__kinds
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
