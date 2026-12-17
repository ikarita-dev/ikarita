---
type: Part
title: "module ikarita-reader-rust::merge"
description: "The module parts of one crate from the occurrences of its targets (04b, \"cfg conditions\"; 02d, rules 4 to 7 of \"Crates with a library and binaries\"): one part for each module path inside a target; across targets, one part for a file in common, else the crate key with `~`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::merge`

# module `ikarita-reader-rust::merge`

- Kind: module
- Code: [`crates/reader-rust/src/merge.rs`](../../../../crates/reader-rust/src/merge.rs)

## What it does

> The module parts of one crate from the occurrences of its targets
> (04b, "cfg conditions"; 02d, rules 4 to 7 of "Crates with a library
> and binaries"): one part for each module path inside a target; across
> targets, one part for a file in common, else the crate key with `~`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/merge.rs:8`](../../../../crates/reader-rust/src/merge.rs#L8)
- [module `ikarita-reader-rust::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-rust/src/merge.rs:10`](../../../../crates/reader-rust/src/merge.rs#L10)
- [module `ikarita-reader-rust::module_ids`](module_ids.md) · approximate · `use` line · [`crates/reader-rust/src/merge.rs:11`](../../../../crates/reader-rust/src/merge.rs#L11)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line · [`crates/reader-rust/src/merge.rs:12`](../../../../crates/reader-rust/src/merge.rs#L12)

Indirect: 15 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::crates`](crates.md) · approximate · path in the code · [`crates/reader-rust/src/crates.rs:317`](../../../../crates/reader-rust/src/crates.rs#L317)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:14`](../../../../crates/reader-rust/src/parts.rs#L14)
- [module `ikarita-reader-rust::workspaces`](workspaces.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces.rs:15`](../../../../crates/reader-rust/src/workspaces.rs#L15)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]
  crate__ikarita_reader_rust__kinds["module kinds"]
  crate__ikarita_reader_rust__merge["module merge"]:::this
  crate__ikarita_reader_rust__module_Uids["module module_ids"]
  crate__ikarita_reader_rust__parts["module parts"]
  crate__ikarita_reader_rust__walk["module walk"]
  crate__ikarita_reader_rust__workspaces["module workspaces"]
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__merge
  crate__ikarita_reader_rust__merge -.-> crate__ikarita_model
  crate__ikarita_reader_rust__merge -.-> crate__ikarita_reader_rust__kinds
  crate__ikarita_reader_rust__merge -.-> crate__ikarita_reader_rust__module_Uids
  crate__ikarita_reader_rust__merge -.-> crate__ikarita_reader_rust__walk
  crate__ikarita_reader_rust__parts -.-> crate__ikarita_reader_rust__merge
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__merge
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
