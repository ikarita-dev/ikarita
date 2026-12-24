---
type: Part
title: "module ikarita-reader-go::folders::path"
description: "The path of a Go expression (28a, D713): its fixed text or its fixed start, through `+`, `filepath.Join`, `fmt.Sprintf` and the names of the function and of the file, at most 4."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::folders`](../folders.md) › module `ikarita-reader-go::folders::path`

# module `ikarita-reader-go::folders::path`

- Kind: module
- Code: [`crates/reader-go/src/folders/path.rs`](../../../../../crates/reader-go/src/folders/path.rs)

## What it does

> The path of a Go expression (28a, D713): its fixed text or its fixed start, through `+`, `filepath.Join`, `fmt.Sprintf` and the names of the function and of the file, at most 4.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-go/src/folders/path.rs:5`](../../../../../crates/reader-go/src/folders/path.rs#L5)
- [module `ikarita-reader-go::address`](../address.md) · approximate · `use` line · [`crates/reader-go/src/folders/path.rs:9`](../../../../../crates/reader-go/src/folders/path.rs#L9)
- [module `ikarita-reader-go::patterns`](../patterns.md) · approximate · `use` line · [`crates/reader-go/src/folders/path.rs:10`](../../../../../crates/reader-go/src/folders/path.rs#L10)

## Used by

- [module `ikarita-reader-go::folders::embed`](embed.md) · approximate · `use` line · [`crates/reader-go/src/folders/embed.rs:9`](../../../../../crates/reader-go/src/folders/embed.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__address["module address"]:::outside
  crate__ikarita_reader_go__folders__embed["module embed"]
  crate__ikarita_reader_go__folders__path["module path"]:::this
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__folders__embed -.-> crate__ikarita_reader_go__folders__path
  crate__ikarita_reader_go__folders__path -.-> crate__ikarita_model
  crate__ikarita_reader_go__folders__path -.-> crate__ikarita_reader_go__address
  crate__ikarita_reader_go__folders__path -.-> crate__ikarita_reader_go__patterns
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
