---
type: Part
title: "module ikarita-reader-rust::uses::constants"
description: "The string constants of each module of each target (04c, \"Binding names\", D363): one pass before the relations, so that a binding call in one crate can name a constant of another crate."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::uses`](../uses.md) › module `ikarita-reader-rust::uses::constants`

# module `ikarita-reader-rust::uses::constants`

- Kind: module
- Code: [`crates/reader-rust/src/uses/constants.rs`](../../../../../crates/reader-rust/src/uses/constants.rs)

## What it does

> The string constants of each module of each target (04c, "Binding
> names", D363): one pass before the relations, so that a binding call
> in one crate can name a constant of another crate.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-rust::code`](../code.md) · approximate · `use` line · [`crates/reader-rust/src/uses/constants.rs:9`](../../../../../crates/reader-rust/src/uses/constants.rs#L9)
- [module `ikarita-reader-rust::lookup`](../lookup.md) · approximate · `use` line · [`crates/reader-rust/src/uses/constants.rs:10`](../../../../../crates/reader-rust/src/uses/constants.rs#L10)
- [module `ikarita-reader-rust::parts`](../parts.md) · approximate · `use` line · [`crates/reader-rust/src/uses/constants.rs:11`](../../../../../crates/reader-rust/src/uses/constants.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__code["module code"]:::outside
  crate__ikarita_reader_rust__lookup["module lookup"]:::outside
  crate__ikarita_reader_rust__parts["module parts"]:::outside
  crate__ikarita_reader_rust__uses__constants["module constants"]:::this
  crate__ikarita_reader_rust__uses__constants -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__uses__constants -.-> crate__ikarita_reader_rust__lookup
  crate__ikarita_reader_rust__uses__constants -.-> crate__ikarita_reader_rust__parts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
