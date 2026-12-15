---
type: Part
title: "module ikarita-reader-rust::workspaces"
description: "The workspaces of the tree (04a, steps 4 and 5 of \"How the reader finds its files\", \"The call of cargo\", \"When cargo metadata fails\"): one call of `cargo metadata` for each candidate that no earlier result covers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::workspaces`

# module `ikarita-reader-rust::workspaces`

- Kind: module
- Code: [`crates/reader-rust/src/workspaces.rs`](../../../../crates/reader-rust/src/workspaces.rs)

## What it does

> The workspaces of the tree (04a, steps 4 and 5 of "How the reader
> finds its files", "The call of cargo", "When cargo metadata fails"):
> one call of `cargo metadata` for each candidate that no earlier result
> covers.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/workspaces.rs:10`](../../../../crates/reader-rust/src/workspaces.rs#L10)
- [module `ikarita-reader-rust::manifest`](manifest.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces.rs:14`](../../../../crates/reader-rust/src/workspaces.rs#L14)
- [module `ikarita-reader-rust::merge`](merge.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces.rs:15`](../../../../crates/reader-rust/src/workspaces.rs#L15)
- [module `ikarita-reader-rust::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-rust/src/workspaces.rs:16`](../../../../crates/reader-rust/src/workspaces.rs#L16)

Indirect: 14 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line · [`crates/reader-rust/src/crates.rs:10`](../../../../crates/reader-rust/src/crates.rs#L10)
- [module `ikarita-reader-rust::entries`](entries.md) · approximate · path in the code · [`crates/reader-rust/src/entries.rs:54`](../../../../crates/reader-rust/src/entries.rs#L54)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__crates["module crates"]
  crate__ikarita_reader_rust__entries["module entries"]
  crate__ikarita_reader_rust__manifest["module manifest"]
  crate__ikarita_reader_rust__merge["module merge"]
  crate__ikarita_reader_rust__resolve["module resolve"]
  crate__ikarita_reader_rust__workspaces["module workspaces"]:::this
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__workspaces
  crate__ikarita_reader_rust__entries -.-> crate__ikarita_reader_rust__workspaces
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_model
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__manifest
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__merge
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__resolve
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_rust__workspaces ["module workspaces"]
    crate__ikarita_reader_rust__workspaces__spelling["module spelling"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::workspaces::spelling`](workspaces/spelling.md) · The spelling of a path from `cargo` (04a, step 5.2): `cargo` can name a manifest in another way than the file list (cargo 1.99 drops the byte 0x7F of a folder name; on macOS, git and cargo can spell a decomposed `é` in two ways). · uses 0, used by 0
