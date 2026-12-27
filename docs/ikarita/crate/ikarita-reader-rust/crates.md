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

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/crates.rs:7`](../../../../crates/reader-rust/src/crates.rs#L7)
- [module `ikarita-reader-rust::merge`](merge.md) · approximate · path in the code · [`crates/reader-rust/src/crates.rs:297`](../../../../crates/reader-rust/src/crates.rs#L297)
- [module `ikarita-reader-rust::resolve`](resolve.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-rust/src/crates.rs:9`](../../../../crates/reader-rust/src/crates.rs#L9)
- [module `ikarita-reader-rust::workspaces`](workspaces.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/crates.rs:10`](../../../../crates/reader-rust/src/crates.rs#L10)

Indirect: 19 more parts, through the parts above.

## Used by

- [module `ikarita-reader-rust::dependencies`](dependencies.md) · approximate · `use` line · [`crates/reader-rust/src/dependencies.rs:11`](../../../../crates/reader-rust/src/dependencies.rs#L11)
- [module `ikarita-reader-rust::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/reader-rust/src/entries.rs:7`](../../../../crates/reader-rust/src/entries.rs#L7)
- [module `ikarita-reader-rust::packages`](packages.md) · approximate · `use` line · [`crates/reader-rust/src/packages.rs:14`](../../../../crates/reader-rust/src/packages.rs#L14)
- [module `ikarita-reader-rust::parts`](parts.md) · approximate · `use` line · [`crates/reader-rust/src/parts.rs:11`](../../../../crates/reader-rust/src/parts.rs#L11)
- [module `ikarita-reader-rust::patterns`](patterns.md) · approximate · `use` line · [`crates/reader-rust/src/patterns.rs:25`](../../../../crates/reader-rust/src/patterns.rs#L25)
- [module `ikarita-reader-rust::request`](request.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/request.rs:26`](../../../../crates/reader-rust/src/request.rs#L26)
- [module `ikarita-reader-rust::uses`](uses.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-rust/src/uses.rs:14`](../../../../crates/reader-rust/src/uses.rs#L14)

Indirect: 8 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_reader_rust__resolve["module resolve"]:::outside
  subgraph crate__ikarita_reader_rust__crates ["module crates"]
    crate__ikarita_reader_rust__crates__files["module files"]
  end
  crate__ikarita_reader_rust__crates__files -.-> crate__ikarita_reader_rust__resolve
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::crates::files`](crates/files.md) · The files that a crate needs, before its walk (04b, "The files of a crate, ahead"; D1100). · uses 1, used by 0
