---
type: Part
title: "module ikarita-reader-rust::packages"
description: "The packages of the catalog that the crates declare and that their code uses, and the environment variables that the code reads (21a): the facts that the core joins with the catalog."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::packages`

# module `ikarita-reader-rust::packages`

- Kind: module
- Code: [`crates/reader-rust/src/packages.rs`](../../../../crates/reader-rust/src/packages.rs)

## What it does

> The packages of the catalog that the crates declare and that their
> code uses, and the environment variables that the code reads (21a):
> the facts that the core joins with the catalog.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-rust/src/packages.rs:9`](../../../../crates/reader-rust/src/packages.rs#L9)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/packages.rs:13`](../../../../crates/reader-rust/src/packages.rs#L13)
- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line · [`crates/reader-rust/src/packages.rs:14`](../../../../crates/reader-rust/src/packages.rs#L14)
- [module `ikarita-reader-rust::dependencies`](dependencies.md) · approximate · `use` line · [`crates/reader-rust/src/packages.rs:15`](../../../../crates/reader-rust/src/packages.rs#L15)
- [module `ikarita-reader-rust::only_types`](only_types.md) · approximate · `use` line · [`crates/reader-rust/src/packages.rs:16`](../../../../crates/reader-rust/src/packages.rs#L16)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:77`](../../../../crates/reader-rust/src/entries.rs#L77)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/uses.rs:17`](../../../../crates/reader-rust/src/uses.rs#L17)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]
  crate__ikarita_reader_rust__crates["module crates"]
  crate__ikarita_reader_rust__dependencies["module dependencies"]
  crate__ikarita_reader_rust__entries["module entries"]
  crate__ikarita_reader_rust__only_Utypes["module only_types"]
  crate__ikarita_reader_rust__packages["module packages"]:::this
  crate__ikarita_reader_rust__uses["module uses"]
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__packages
  crate__ikarita_reader_rust__packages -.-> crate__ikarita_model
  crate__ikarita_reader_rust__packages -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__packages -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__packages -.-> crate__ikarita_reader_rust__dependencies
  crate__ikarita_reader_rust__packages -.-> crate__ikarita_reader_rust__only_Utypes
  crate__ikarita_reader_rust__uses -.-> crate__ikarita_reader_rust__packages
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
