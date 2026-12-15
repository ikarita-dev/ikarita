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

None at this level.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · `use` line · [`crates/reader-go/src/entries.rs:12`](../../../../crates/reader-go/src/entries.rs#L12)
- [module `ikarita-reader-go::modules`](modules.md) · approximate · `use` line · [`crates/reader-go/src/modules.rs:11`](../../../../crates/reader-go/src/modules.rs#L11)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__modules["module modules"]
  crate__ikarita_reader_go__paths["module paths"]:::this
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__paths
  crate__ikarita_reader_go__modules -.-> crate__ikarita_reader_go__paths
  classDef this stroke-width:3px
```
