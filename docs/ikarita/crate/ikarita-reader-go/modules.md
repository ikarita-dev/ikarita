---
type: Part
title: "module ikarita-reader-go::modules"
description: "The Go modules and their packages (05a, \"How the reader finds its files\" and \"The calls of go\"): the calls for each Go module in byte order of its `go.mod`, the short path and the folder of each package, and its files that are in the list."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::modules`

# module `ikarita-reader-go::modules`

- Kind: module
- Code: [`crates/reader-go/src/modules.rs`](../../../../crates/reader-go/src/modules.rs)

## What it does

> The Go modules and their packages (05a, "How the reader finds its
> files" and "The calls of go"): the calls for each Go module in byte
> order of its `go.mod`, the short path and the folder of each package,
> and its files that are in the list.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:9`](../../../../crates/reader-go/src/modules.rs#L9)
- [module `ikarita-reader-go::from_files`](from_files.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:16`](../../../../crates/reader-go/src/modules.rs#L16)
- [module `ikarita-reader-go::golist`](golist.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:13`](../../../../crates/reader-go/src/modules.rs#L13)
- [module `ikarita-reader-go::gomod`](gomod.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:14`](../../../../crates/reader-go/src/modules.rs#L14)
- [module `ikarita-reader-go::paths`](paths.md) · approximate · `use` line · [`crates/reader-go/src/modules.rs:15`](../../../../crates/reader-go/src/modules.rs#L15)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/entries.rs:10`](../../../../crates/reader-go/src/entries.rs#L10)
- [module `ikarita-reader-go::folders`](folders.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:11`](../../../../crates/reader-go/src/folders/resolve.rs#L11)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:11`](../../../../crates/reader-go/src/package.rs#L11)
- [module `ikarita-reader-go::packages`](packages.md) · approximate · `use` line · [`crates/reader-go/src/packages.rs:13`](../../../../crates/reader-go/src/packages.rs#L13)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__folders["module folders"]
  crate__ikarita_reader_go__from_Ufiles["module from_files"]
  crate__ikarita_reader_go__golist["module golist"]
  crate__ikarita_reader_go__gomod["module gomod"]
  crate__ikarita_reader_go__modules["module modules"]:::this
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__packages["module packages"]
  crate__ikarita_reader_go__paths["module paths"]
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__modules
  crate__ikarita_reader_go__folders -.-> crate__ikarita_reader_go__modules
  crate__ikarita_reader_go__modules -.-> crate__ikarita_model
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__from_Ufiles
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__golist
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__gomod
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__paths
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__modules
  crate__ikarita_reader_go__packages -.-> crate__ikarita_reader_go__modules
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
