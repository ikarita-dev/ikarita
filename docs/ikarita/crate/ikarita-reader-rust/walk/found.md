---
type: Part
title: "module ikarita-reader-rust::walk::found"
description: "What the walk of a module tree gives: the occurrences of the modules and the scopes of code (04b, \"The module tree\")."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::walk`](../walk.md) › module `ikarita-reader-rust::walk::found`

# module `ikarita-reader-rust::walk::found`

- Kind: module
- Code: [`crates/reader-rust/src/walk/found.rs`](../../../../../crates/reader-rust/src/walk/found.rs)

## What it does

> What the walk of a module tree gives: the occurrences of the modules
> and the scopes of code (04b, "The module tree").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/walk/found.rs:6`](../../../../../crates/reader-rust/src/walk/found.rs#L6)
- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/walk/found.rs:8`](../../../../../crates/reader-rust/src/walk/found.rs#L8)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__walk__found["module found"]:::this
  crate__ikarita_reader_rust__walk__found -.-> crate__ikarita_model
  crate__ikarita_reader_rust__walk__found -.-> crate__ikarita_reader_rust__code
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
