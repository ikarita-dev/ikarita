---
type: Part
title: "module ikarita-reader-rust::code"
description: "What the relations need from the code of one scope (04c): the code of a file without the inline modules in it, or the body of one inline module."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::code`

# module `ikarita-reader-rust::code`

- Kind: module
- Code: [`crates/reader-rust/src/code.rs`](../../../../crates/reader-rust/src/code.rs)

## What it does

> What the relations need from the code of one scope (04c): the code of
> a file without the inline modules in it, or the body of one inline
> module. A scope holds its `use` paths, the other paths with two names
> or more, the binding calls and, at the top of a file, the items
> `extern crate x as y;`. The paths inside attributes, in a visibility
> and inside a macro call are not visited, and no test item is visited.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/code.rs:14`](../../../../crates/reader-rust/src/code.rs#L14)
- [module `ikarita-reader-rust::attrs`](attrs.md) · approximate · `use` line · [`crates/reader-rust/src/code.rs:16`](../../../../crates/reader-rust/src/code.rs#L16)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/code.rs:17`](../../../../crates/reader-rust/src/code.rs#L17)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-rust/src/lookup.rs:14`](../../../../crates/reader-rust/src/lookup.rs#L14)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/patterns/strip.rs:10`](../../../../crates/reader-rust/src/patterns/strip.rs#L10)
- [module `ikarita-reader-rust::source`](source.md) · approximate · `use` line · [`crates/reader-rust/src/source.rs:15`](../../../../crates/reader-rust/src/source.rs#L15)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line · [`crates/reader-rust/src/uses.rs:13`](../../../../crates/reader-rust/src/uses.rs#L13)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/walk.rs:13`](../../../../crates/reader-rust/src/walk.rs#L13)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__attrs["module attrs"]
  crate__ikarita_reader_rust__code["module code"]:::this
  crate__ikarita_reader_rust__lookup["module lookup"]
  crate__ikarita_reader_rust__patterns["module patterns"]
  crate__ikarita_reader_rust__source["module source"]
  crate__ikarita_reader_rust__uses["module uses"]
  crate__ikarita_reader_rust__walk["module walk"]
  crate__ikarita_reader_rust__code -.-> crate__ikarita_model
  crate__ikarita_reader_rust__code -.-> crate__ikarita_reader_rust__attrs
  crate__ikarita_reader_rust__code -.-> crate__ikarita_reader_rust__source
  crate__ikarita_reader_rust__lookup -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__patterns -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__source -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__uses -.-> crate__ikarita_reader_rust__code
  crate__ikarita_reader_rust__walk -.-> crate__ikarita_reader_rust__code
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
