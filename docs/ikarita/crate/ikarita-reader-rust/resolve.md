---
type: Part
title: "module ikarita-reader-rust::resolve"
description: "The file of a `mod x;` item (04b, \"The module tree\"): the module folder of a file, the inline modules around the item, `#[path]`, and `x.rs` before `x/mod.rs`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) › module `ikarita-reader-rust::resolve`

# module `ikarita-reader-rust::resolve`

- Kind: module
- Code: [`crates/reader-rust/src/resolve.rs`](../../../../crates/reader-rust/src/resolve.rs)

## What it does

> The file of a `mod x;` item (04b, "The module tree"): the module
> folder of a file, the inline modules around the item, `#[path]`, and
> `x.rs` before `x/mod.rs`. A folder is a path relative to the root of
> the tree; the root itself is the empty text.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-rust::copies`](copies.md) · approximate · `use` line · [`crates/reader-rust/src/copies.rs:10`](../../../../crates/reader-rust/src/copies.rs#L10)
- [module `ikarita-reader-rust::crates`](crates.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/crates.rs:9`](../../../../crates/reader-rust/src/crates.rs#L9)
- [module `ikarita-reader-rust::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/walk.rs:16`](../../../../crates/reader-rust/src/walk.rs#L16)
- [module `ikarita-reader-rust::workspaces`](workspaces.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/workspaces.rs:117`](../../../../crates/reader-rust/src/workspaces.rs#L117)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_rust__copies["module copies"]
  crate__ikarita_reader_rust__crates["module crates"]
  crate__ikarita_reader_rust__resolve["module resolve"]:::this
  crate__ikarita_reader_rust__walk["module walk"]
  crate__ikarita_reader_rust__workspaces["module workspaces"]
  crate__ikarita_reader_rust__copies -.-> crate__ikarita_reader_rust__resolve
  crate__ikarita_reader_rust__crates -.-> crate__ikarita_reader_rust__resolve
  crate__ikarita_reader_rust__walk -.-> crate__ikarita_reader_rust__resolve
  crate__ikarita_reader_rust__workspaces -.-> crate__ikarita_reader_rust__resolve
  classDef this stroke-width:3px
```
