---
type: Part
title: "module ikarita-reader-rust::dependencies"
description: "The Cargo dependencies (04c, \"Cargo dependencies\"): a normal dependency with a `path` that is the folder of a crate B gives one exact fact from A to B, with the lowest line of a key of B in a table of normal dependencies of the `Cargo.toml` of A."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::dependencies`

# module `ikarita-reader-rust::dependencies`

- Kind: module
- Code: [`crates/reader-rust/src/dependencies.rs`](../../../../crates/reader-rust/src/dependencies.rs)

## What it does

> The Cargo dependencies (04c, "Cargo dependencies"): a normal
> dependency with a `path` that is the folder of a crate B gives one
> exact fact from A to B, with the lowest line of a key of B in a table
> of normal dependencies of the `Cargo.toml` of A.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/dependencies.rs:8`](../../../../crates/reader-rust/src/dependencies.rs#L8)
- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line · [`crates/reader-rust/src/dependencies.rs:11`](../../../../crates/reader-rust/src/dependencies.rs#L11)

Indirect: 21 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::packages`](packages.md) · approximate · `use` line · [`crates/reader-rust/src/packages.rs:15`](../../../../crates/reader-rust/src/packages.rs#L15)
- [module `ikarita-reader-rust::request`](request.md) · approximate · `use` line · [`crates/reader-rust/src/request.rs:25`](../../../../crates/reader-rust/src/request.rs#L25)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · 1 relation of a part inside · [`crates/reader-rust/src/uses/crate_names.rs:7`](../../../../crates/reader-rust/src/uses/crate_names.rs#L7)

Indirect: 13 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]
  crate__ikarita_reader_rust__dependencies["module dependencies"]:::this
  crate__ikarita_reader_rust__packages["module packages"]
  crate__ikarita_reader_rust__request["module request"]
  crate__ikarita_reader_rust__uses["module uses"]
  crate__ikarita_reader_rust__dependencies -.-> crate__ikarita_model
  crate__ikarita_reader_rust__dependencies -.-> crate__ikarita_reader_rust__crates
  crate__ikarita_reader_rust__packages -.-> crate__ikarita_reader_rust__dependencies
  crate__ikarita_reader_rust__request -.-> crate__ikarita_reader_rust__dependencies
  crate__ikarita_reader_rust__uses -.-> crate__ikarita_reader_rust__dependencies
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
