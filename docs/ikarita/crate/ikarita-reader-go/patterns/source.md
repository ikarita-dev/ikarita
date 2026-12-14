---
type: Part
title: "module ikarita-reader-go::patterns::source"
description: "The files of the unit of a Go pattern (05a, \"The memory of the reader\"): each file gives its syntax tree one at a time, the tree that the reader kept, or else a tree parsed again from the file and dropped after its visit."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-go`](../../ikarita-reader-go.md) › [module `ikarita-reader-go::patterns`](../patterns.md) › module `ikarita-reader-go::patterns::source`

# module `ikarita-reader-go::patterns::source`

- Kind: module
- Code: [`crates/reader-go/src/patterns/source.rs`](../../../../../crates/reader-go/src/patterns/source.rs)

## What it does

> The files of the unit of a Go pattern (05a, "The memory of the
> reader"): each file gives its syntax tree one at a time, the tree that
> the reader kept, or else a tree parsed again from the file and dropped
> after its visit. So the memory of the patterns depends on the kept
> trees and the largest file, not on the sum of the files of a package.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::package`](../package.md) · approximate · path in the code · [`crates/reader-go/src/patterns/source.rs:110`](../../../../../crates/reader-go/src/patterns/source.rs#L110)
- [module `ikarita-reader-go::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/patterns/source.rs:10`](../../../../../crates/reader-go/src/patterns/source.rs#L10)
- [module `ikarita-reader-go::tokens`](../tokens.md) · approximate · path in the code · [`crates/reader-go/src/patterns/source.rs:15`](../../../../../crates/reader-go/src/patterns/source.rs#L15)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__package["module package"]:::outside
  crate__ikarita_reader_go__parse["module parse"]:::outside
  crate__ikarita_reader_go__patterns__source["module source"]:::this
  crate__ikarita_reader_go__tokens["module tokens"]:::outside
  crate__ikarita_reader_go__patterns__source -.-> crate__ikarita_reader_go__package
  crate__ikarita_reader_go__patterns__source -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__patterns__source -.-> crate__ikarita_reader_go__tokens
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
