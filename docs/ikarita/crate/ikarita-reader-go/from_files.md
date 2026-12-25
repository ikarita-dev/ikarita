---
type: Part
title: "module ikarita-reader-go::from_files"
description: "Makes the list of the Go packages from the files alone, so an app gets its map also when the computer has no go or an old one."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::from_files`

# module `ikarita-reader-go::from_files`

- Kind: module
- Code: [`crates/reader-go/src/from_files.rs`](../../../../crates/reader-go/src/from_files.rs)

## What it does

The description file:

> Makes the list of the Go packages from the files alone, so an app gets its map also when the computer has no go or an old one. It gives the same packages as go list; constraint.rs says which files go builds and gomod.rs reads the go.mod.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 3382b22.

The doc comment:

> The Go module and its packages from the files alone (05a, "When go
> cannot answer"): the same list as `go list` gives, for a `go.mod` that
> asks for a newer Go than the installed one and for a computer with no
> `go`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:9`](../../../../crates/reader-go/src/from_files.rs#L9)
- [module `ikarita-reader-go::constraint`](constraint.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:11`](../../../../crates/reader-go/src/from_files.rs#L11)
- [module `ikarita-reader-go::golist`](golist.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/from_files.rs:12`](../../../../crates/reader-go/src/from_files.rs#L12)
- [module `ikarita-reader-go::gomod`](gomod.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:13`](../../../../crates/reader-go/src/from_files.rs#L13)
- [module `ikarita-reader-go::paths`](paths.md) · approximate · `use` line · [`crates/reader-go/src/from_files.rs:14`](../../../../crates/reader-go/src/from_files.rs#L14)

## Used by

- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:12`](../../../../crates/reader-go/src/modules.rs#L12)

Indirect: 10 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__constraint["module constraint"]
  crate__ikarita_reader_go__from_Ufiles["module from_files"]:::this
  crate__ikarita_reader_go__golist["module golist"]
  crate__ikarita_reader_go__gomod["module gomod"]
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__paths["module paths"]
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_model
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__constraint
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__golist
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__gomod
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__paths
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__from_Ufiles
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
