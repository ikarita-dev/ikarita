---
type: Part
title: "module ikarita-reader-go::paths"
description: "The paths of the Go reader (05a, \"How the reader finds its files\"): the skipped paths, the candidates and the joins of folders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::paths`

# module `ikarita-reader-go::paths`

- Kind: module
- Code: [`crates/reader-go/src/paths.rs`](../../../../crates/reader-go/src/paths.rs)

## What it does

> The paths of the Go reader (05a, "How the reader finds its files"):
> the skipped paths, the candidates and the joins of folders.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line · [`crates/reader-go/src/entries.rs:12`](../../../../crates/reader-go/src/entries.rs#L12)
- [module `ikarita-reader-go::folders`](folders.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:13`](../../../../crates/reader-go/src/folders/resolve.rs#L13)
- [module `ikarita-reader-go::from_files`](from_files.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:14`](../../../../crates/reader-go/src/from_files.rs#L14)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line · [`crates/reader-go/src/modules.rs:11`](../../../../crates/reader-go/src/modules.rs#L11)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__folders["module folders"]
  crate__ikarita_reader_go__from_Ufiles["module from_files"]
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__paths["module paths"]:::this
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__paths
  crate__ikarita_reader_go__folders -.-> crate__ikarita_reader_go__paths
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__paths
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__paths
  classDef this stroke-width:3px
```
