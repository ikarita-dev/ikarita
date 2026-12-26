---
type: Part
title: "module ikarita-reader-rust::request::not_followed"
description: "What the list of the addresses of a Rust file can miss (33c): a person who reads the list must know that an address can be missing."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::not_followed`

# module `ikarita-reader-rust::request::not_followed`

- Kind: module
- Code: [`crates/reader-rust/src/request/not_followed.rs`](../../../../../crates/reader-rust/src/request/not_followed.rs)

## What it does

> What the list of the addresses of a Rust file can miss (33c): a person who reads the list must know that an address can be missing.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/request/not_followed.rs:5`](../../../../../crates/reader-rust/src/request/not_followed.rs#L5)
- [module `ikarita-reader-rust::crates`](../crates.md) · approximate · `use` line · [`crates/reader-rust/src/request/not_followed.rs:8`](../../../../../crates/reader-rust/src/request/not_followed.rs#L8)
- [module `ikarita-reader-rust::parts`](../parts.md) · approximate · `use` line · [`crates/reader-rust/src/request/not_followed.rs:9`](../../../../../crates/reader-rust/src/request/not_followed.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]:::outside
  crate__ikarita_reader_rust__parts["module parts"]:::outside
  crate__ikarita_reader_rust__request__not_Ufollowed["module not_followed"]:::this
  crate__ikarita_reader_rust__request__not_Ufollowed -.-> crate__ikarita_model
  crate__ikarita_reader_rust__request__not_Ufollowed -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__request__not_Ufollowed -.-> crate__ikarita_reader_rust__parts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
