---
type: Part
title: "module ikarita-reader-rust::code::budget"
description: "The budget of paths of one file (04c, \"The budget of paths\"): the reader keeps at most `PATHS` code facts of one file, over all its scopes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::code`](../code.md) › module `ikarita-reader-rust::code::budget`

# module `ikarita-reader-rust::code::budget`

- Kind: module
- Code: [`crates/reader-rust/src/code/budget.rs`](../../../../../crates/reader-rust/src/code/budget.rs)

## What it does

> The budget of paths of one file (04c, "The budget of paths"): the
> reader keeps at most `PATHS` code facts of one file, over all its
> scopes. A hostile file with very many different paths then keeps a
> small, fixed part of them, and the map says that the file is not
> complete (D163).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::code::folders`](folders.md) · approximate · `use` line · [`crates/reader-rust/src/code/folders.rs:17`](../../../../../crates/reader-rust/src/code/folders.rs#L17)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__code__budget["module budget"]:::this
  crate__ikarita_reader_rust__code__folders["module folders"]
  crate__ikarita_reader_rust__code__folders -.-> crate__ikarita_reader_rust__code__budget
  classDef this stroke-width:3px
```
