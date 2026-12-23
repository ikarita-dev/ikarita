---
type: Part
title: "module ikarita-reader-rust::comments"
description: "The comments of a Rust file (29a, D595), from its tokens, and of a TOML file, from its tree."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::comments`

# module `ikarita-reader-rust::comments`

- Kind: module
- Code: [`crates/reader-rust/src/comments.rs`](../../../../crates/reader-rust/src/comments.rs)

## What it does

> The comments of a Rust file (29a, D595), from its tokens, and of a TOML file, from its tree.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/comments.rs:6`](../../../../crates/reader-rust/src/comments.rs#L6)
- [module `ikarita-reader-rust::guard`](guard.md) · approximate · `use` line · [`crates/reader-rust/src/comments.rs:10`](../../../../crates/reader-rust/src/comments.rs#L10)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/comments.rs:11`](../../../../crates/reader-rust/src/comments.rs#L11)

Indirect: 17 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__comments["module comments"]:::this
  crate__ikarita_reader_rust__guard["module guard"]
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__comments -.-> crate__ikarita_model
  crate__ikarita_reader_rust__comments -.-> crate__ikarita_reader_rust__guard
  crate__ikarita_reader_rust__comments -.-> crate__ikarita_reader_rust__source
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
