---
type: Part
title: "module ikarita-reader-rust::module_ids"
description: "The module paths of one crate, each with one number: a path is its parent and one name, so a deeper path costs one step, not the length of the path."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::module_ids`

# module `ikarita-reader-rust::module_ids`

- Kind: module
- Code: [`crates/reader-rust/src/module_ids.rs`](../../../../crates/reader-rust/src/module_ids.rs)

## What it does

> The module paths of one crate, each with one number: a path is its
> parent and one name, so a deeper path costs one step, not the length
> of the path. The same path in two targets has the same number.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-rust/src/lookup.rs:15`](../../../../crates/reader-rust/src/lookup.rs#L15)
- [module `ikarita-reader-rust::merge`](merge.md) · approximate · `use` line · [`crates/reader-rust/src/merge.rs:11`](../../../../crates/reader-rust/src/merge.rs#L11)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:15`](../../../../crates/reader-rust/src/parts.rs#L15)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/uses.rs:16`](../../../../crates/reader-rust/src/uses.rs#L16)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/walk.rs:15`](../../../../crates/reader-rust/src/walk.rs#L15)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__lookup["module lookup"]
  crate__ikarita_reader_rust__merge["module merge"]
  crate__ikarita_reader_rust__module_Uids["module module_ids"]:::this
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__uses["module uses"]
  crate__ikarita_reader_rust__walk["module walk"]
  crate__ikarita_reader_rust__lookup -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__merge -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__uses -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__walk -.-> crate__ikarita_reader_rust__module_Uids
  classDef this stroke-width:3px
```
