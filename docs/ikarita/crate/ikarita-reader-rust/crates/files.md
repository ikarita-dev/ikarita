---
type: Part
title: "module ikarita-reader-rust::crates::files"
description: "The files that a crate needs, before its walk (04b, \"The files of a crate, ahead\"; D1100)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::crates`](../crates.md) › module `ikarita-reader-rust::crates::files`

# module `ikarita-reader-rust::crates::files`

- Kind: module
- Code: [`crates/reader-rust/src/crates/files.rs`](../../../../../crates/reader-rust/src/crates/files.rs)

## What it does

> The files that a crate needs, before its walk (04b, "The files of a
> crate, ahead"; D1100).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::resolve`](../resolve.md) · approximate · `use` line · [`crates/reader-rust/src/crates/files.rs:8`](../../../../../crates/reader-rust/src/crates/files.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__crates__files["module files"]:::this
  crate__ikarita_reader_rust__resolve["module resolve"]:::outside
  crate__ikarita_reader_rust__crates__files -.-> crate__ikarita_reader_rust__resolve
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
