---
type: Part
title: "module ikarita-reader-rust::uses::crate_names"
description: "The crate names of each target (04c, \"The names of the crates in the code\"), and the module trees of all crates, for the lookup."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::uses`](../uses.md) › module `ikarita-reader-rust::uses::crate_names`

# module `ikarita-reader-rust::uses::crate_names`

- Kind: module
- Code: [`crates/reader-rust/src/uses/crate_names.rs`](../../../../../crates/reader-rust/src/uses/crate_names.rs)

## What it does

> The crate names of each target (04c, "The names of the crates in the
> code"), and the module trees of all crates, for the lookup.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::crates`](../crates.md) · approximate · `use` line · [`crates/reader-rust/src/uses/crate_names.rs:6`](../../../../../crates/reader-rust/src/uses/crate_names.rs#L6)
- [module `ikarita-reader-rust::dependencies`](../dependencies.md) · approximate · `use` line · [`crates/reader-rust/src/uses/crate_names.rs:7`](../../../../../crates/reader-rust/src/uses/crate_names.rs#L7)
- [module `ikarita-reader-rust::lookup`](../lookup.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/uses/crate_names.rs:8`](../../../../../crates/reader-rust/src/uses/crate_names.rs#L8)
- [module `ikarita-reader-rust::module_ids`](../module_ids.md) · approximate · `use` line · [`crates/reader-rust/src/uses/crate_names.rs:9`](../../../../../crates/reader-rust/src/uses/crate_names.rs#L9)
- [module `ikarita-reader-rust::parts`](../parts.md) · approximate · `use` line · [`crates/reader-rust/src/uses/crate_names.rs:10`](../../../../../crates/reader-rust/src/uses/crate_names.rs#L10)

## Used by

- [module `ikarita-reader-rust::uses::handlers`](handlers.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/uses/handlers.rs:9`](../../../../../crates/reader-rust/src/uses/handlers.rs#L9)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__crates["module crates"]:::outside
  crate__ikarita_reader_rust__dependencies["module dependencies"]:::outside
  crate__ikarita_reader_rust__lookup["module lookup"]:::outside
  crate__ikarita_reader_rust__module_Uids["module module_ids"]:::outside
  crate__ikarita_reader_rust__parts["module parts"]:::outside
  crate__ikarita_reader_rust__uses__crate_Unames["module crate_names"]:::this
  crate__ikarita_reader_rust__uses__handlers["module handlers"]
  crate__ikarita_reader_rust__uses__crate_Unames -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__uses__crate_Unames -.-> crate__ikarita_reader_rust__dependencies
  crate__ikarita_reader_rust__uses__crate_Unames -.-> crate__ikarita_reader_rust__lookup
  crate__ikarita_reader_rust__uses__crate_Unames -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__uses__crate_Unames -.-> crate__ikarita_reader_rust__parts
  crate__ikarita_reader_rust__uses__handlers -.-> crate__ikarita_reader_rust__uses__crate_Unames
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
