---
type: Part
title: "module ikarita-reader-rust::copies"
description: "The copies of published crates (04a, \"Copies of published crates\"): a `Cargo.toml` that `cargo package` wrote is not a candidate, no candidate inside its folder is searched, and no part owns the files of its folder."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::copies`

# module `ikarita-reader-rust::copies`

- Kind: module
- Code: [`crates/reader-rust/src/copies.rs`](../../../../crates/reader-rust/src/copies.rs)

## What it does

> The copies of published crates (04a, "Copies of published crates"):
> a `Cargo.toml` that `cargo package` wrote is not a candidate, no
> candidate inside its folder is searched, and no part owns the files of
> its folder.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/copies.rs:8`](../../../../crates/reader-rust/src/copies.rs#L8)
- [module `ikarita-reader-rust::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-rust/src/copies.rs:10`](../../../../crates/reader-rust/src/copies.rs#L10)

## Used by

- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:85`](../../../../crates/reader-rust/src/entries.rs#L85)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__copies["module copies"]:::this
  crate__ikarita_reader_rust__entries["module entries"]
  crate__ikarita_reader_rust__resolve["module resolve"]
  crate__ikarita_reader_rust__copies -.-> crate__ikarita_model
  crate__ikarita_reader_rust__copies -.-> crate__ikarita_reader_rust__resolve
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__copies
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
