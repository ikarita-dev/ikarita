---
type: Part
title: "module ikarita-reader-rust::code::folders::text"
description: "The text of a path while the reader follows it (28a, D713): its start, its fixed part, and whether a build writes it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-rust`](../../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../../code.md) › [module `ikarita-reader-rust::code::folders`](../folders.md) › module `ikarita-reader-rust::code::folders::text`

# module `ikarita-reader-rust::code::folders::text`

- Kind: module
- Code: [`crates/reader-rust/src/code/folders/text.rs`](../../../../../../crates/reader-rust/src/code/folders/text.rs)

## What it does

> The text of a path while the reader follows it (28a, D713): its start, its fixed part, and whether a build writes it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/code/folders/text.rs:3`](../../../../../../crates/reader-rust/src/code/folders/text.rs#L3)

## Used by

- [module `ikarita-reader-rust::code::folders::path`](path.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code/folders/path.rs:8`](../../../../../../crates/reader-rust/src/code/folders/path.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code__folders__path["module path"]
  crate__ikarita_reader_rust__code__folders__text["module text"]:::this
  crate__ikarita_reader_rust__code__folders__path -.-> crate__ikarita_reader_rust__code__folders__text
  crate__ikarita_reader_rust__code__folders__text -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
