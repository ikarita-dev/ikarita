---
type: Part
title: "module ikarita-reader-rust::crates"
description: "The crates (04a, step 6 of \"How the reader finds its files\", \"Crates\", \"The output\", \"Tags\"): the packages of the kept workspaces that are candidates and have a library or a `bin` target."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::crates`

# module `ikarita-reader-rust::crates`

- Kind: module
- Code: [`crates/reader-rust/src/crates.rs`](../../../../crates/reader-rust/src/crates.rs)

## What it does

> The crates (04a, step 6 of "How the reader finds its files", "Crates",
> "The output", "Tags"): the packages of the kept workspaces that are
> candidates and have a library or a `bin` target.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/crates.rs:7`](../../../../crates/reader-rust/src/crates.rs#L7)
- [module `ikarita-reader-rust::merge`](merge.md) · approximate · path in the code · [`crates/reader-rust/src/crates.rs:267`](../../../../crates/reader-rust/src/crates.rs#L267)
- [module `ikarita-reader-rust::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-rust/src/crates.rs:9`](../../../../crates/reader-rust/src/crates.rs#L9)
- [module `ikarita-reader-rust::workspaces`](workspaces.md) · approximate · `use` line · [`crates/reader-rust/src/crates.rs:10`](../../../../crates/reader-rust/src/crates.rs#L10)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::dependencies`](dependencies.md) · approximate · `use` line · [`crates/reader-rust/src/dependencies.rs:11`](../../../../crates/reader-rust/src/dependencies.rs#L11)
- [module `ikarita-reader-rust::entries`](entries.md) · approximate · `use` line · [`crates/reader-rust/src/entries.rs:7`](../../../../crates/reader-rust/src/entries.rs#L7)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:10`](../../../../crates/reader-rust/src/parts.rs#L10)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line · [`crates/reader-rust/src/patterns.rs:23`](../../../../crates/reader-rust/src/patterns.rs#L23)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line · [`crates/reader-rust/src/uses.rs:14`](../../../../crates/reader-rust/src/uses.rs#L14)

Indirect: 8 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]:::this
  crate__ikarita_reader_rust__dependencies["module dependencies"]
  crate__ikarita_reader_rust__entries["module entries"]
  crate__ikarita_reader_rust__merge["module merge"]
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__patterns["module patterns"]
  crate__ikarita_reader_rust__resolve["module resolve"]
  crate__ikarita_reader_rust__uses["module uses"]
  crate__ikarita_reader_rust__workspaces["module workspaces"]
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_model
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__merge
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__resolve
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__workspaces
  crate__ikarita_reader_rust__dependencies -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__patterns -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__uses -.-> crate__ikarita_reader_rust__crates
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
