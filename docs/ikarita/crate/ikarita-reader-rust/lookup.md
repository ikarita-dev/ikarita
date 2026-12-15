---
type: Part
title: "module ikarita-reader-rust::lookup"
description: "The resolution of one path by its text (04c, \"The resolution of one path\"): the start (`crate`, `self`, `super`, a leading `::`, an alias, a module inside the module, a crate name, the root in edition 2015), then the deepest module that the text names and that exists (D132)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::lookup`

# module `ikarita-reader-rust::lookup`

- Kind: module
- Code: [`crates/reader-rust/src/lookup.rs`](../../../../crates/reader-rust/src/lookup.rs)

## What it does

> The resolution of one path by its text (04c, "The resolution of one
> path"): the start (`crate`, `self`, `super`, a leading `::`, an alias,
> a module inside the module, a crate name, the root in edition 2015),
> then the deepest module that the text names and that exists (D132).
> There is no type-check and no macro expansion. Each module path has a
> number with a map of its children, so each name of a path costs one
> step, and each alias of a module is resolved one time.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-rust/src/lookup.rs:12`](../../../../crates/reader-rust/src/lookup.rs#L12)
- [module `ikarita-reader-rust::code`](code.md) · approximate · `use` line · [`crates/reader-rust/src/lookup.rs:14`](../../../../crates/reader-rust/src/lookup.rs#L14)
- [module `ikarita-reader-rust::module_ids`](module_ids.md) · approximate · `use` line · [`crates/reader-rust/src/lookup.rs:15`](../../../../crates/reader-rust/src/lookup.rs#L15)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/uses.rs:16`](../../../../crates/reader-rust/src/uses.rs#L16)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__code["module code"]
  crate__ikarita_reader_rust__lookup["module lookup"]:::this
  crate__ikarita_reader_rust__module_Uids["module module_ids"]
  crate__ikarita_reader_rust__uses["module uses"]
  crate__ikarita_reader_rust__lookup -.-> crate__ikarita_model
  crate__ikarita_reader_rust__lookup -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__lookup -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__uses -.-> crate__ikarita_reader_rust__lookup
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
