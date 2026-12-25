---
type: Part
title: "module ikarita-reader-go::golist"
description: "The two calls of `go` for one Go module (05a, \"The calls of go\"), and the fields of their output that the reader uses."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::golist`

# module `ikarita-reader-go::golist`

- Kind: module
- Code: [`crates/reader-go/src/golist.rs`](../../../../crates/reader-go/src/golist.rs)

## What it does

> The two calls of `go` for one Go module (05a, "The calls of go"), and
> the fields of their output that the reader uses.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/golist.rs:4`](../../../../crates/reader-go/src/golist.rs#L4)

## Used by

- [module `ikarita-reader-go::from_files`](from_files.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/from_files.rs:12`](../../../../crates/reader-go/src/from_files.rs#L12)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/modules.rs:10`](../../../../crates/reader-go/src/modules.rs#L10)

Indirect: 11 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__from_Ufiles["module from_files"]
  crate__ikarita_reader_go__golist["module golist"]:::this
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__from_Ufiles -.-> crate__ikarita_reader_go__golist
  crate__ikarita_reader_go__golist -.-> crate__ikarita_model
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__golist
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
