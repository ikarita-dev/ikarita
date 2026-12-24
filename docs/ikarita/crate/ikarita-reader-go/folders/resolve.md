---
type: Part
title: "module ikarita-reader-go::folders::resolve"
description: "The folders of all the Go packages (28a, D713, D715): where each path starts, and what each folder of `//go:embed` is for, through the names of the packages."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::folders`](../folders.md) › module `ikarita-reader-go::folders::resolve`

# module `ikarita-reader-go::folders::resolve`

- Kind: module
- Code: [`crates/reader-go/src/folders/resolve.rs`](../../../../../crates/reader-go/src/folders/resolve.rs)

## What it does

> The folders of all the Go packages (28a, D713, D715): where each path starts, and what each folder of `//go:embed` is for, through the names of the packages.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-go/src/folders/resolve.rs:6`](../../../../../crates/reader-go/src/folders/resolve.rs#L6)
- [module `ikarita-reader-go::folders::embed`](embed.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/folders/resolve.rs:8`](../../../../../crates/reader-go/src/folders/resolve.rs#L8)
- [module `ikarita-reader-go::modules`](../modules.md) · approximate · `use` line · [`crates/reader-go/src/folders/resolve.rs:9`](../../../../../crates/reader-go/src/folders/resolve.rs#L9)
- [module `ikarita-reader-go::package`](../package.md) · approximate · `use` line · [`crates/reader-go/src/folders/resolve.rs:10`](../../../../../crates/reader-go/src/folders/resolve.rs#L10)
- [module `ikarita-reader-go::paths`](../paths.md) · approximate · `use` line · [`crates/reader-go/src/folders/resolve.rs:11`](../../../../../crates/reader-go/src/folders/resolve.rs#L11)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__folders__embed["module embed"]
  crate__ikarita_reader_go__folders__resolve["module resolve"]:::this
  crate__ikarita_reader_go__modules["module modules"]:::outside
  crate__ikarita_reader_go__package["module package"]:::outside
  crate__ikarita_reader_go__paths["module paths"]:::outside
  crate__ikarita_reader_go__folders__resolve -.-> crate__ikarita_model
  crate__ikarita_reader_go__folders__resolve -.-> crate__ikarita_reader_go__folders__embed
  crate__ikarita_reader_go__folders__resolve -.-> crate__ikarita_reader_go__modules
  crate__ikarita_reader_go__folders__resolve -.-> crate__ikarita_reader_go__package
  crate__ikarita_reader_go__folders__resolve -.-> crate__ikarita_reader_go__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
