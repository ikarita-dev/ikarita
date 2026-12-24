---
type: Part
title: "module ikarita-reader-go::relations"
description: "The relations of the Go reader (05b, \"Relations\"): the import table, one fact `go-import` for each pair and file with the lowest line, and the imports of an ambiguous path."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::relations`

# module `ikarita-reader-go::relations`

- Kind: module
- Code: [`crates/reader-go/src/relations.rs`](../../../../crates/reader-go/src/relations.rs)

## What it does

> The relations of the Go reader (05b, "Relations"): the import table,
> one fact `go-import` for each pair and file with the lowest line, and
> the imports of an ambiguous path.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/relations.rs:7`](../../../../crates/reader-go/src/relations.rs#L7)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/relations.rs:9`](../../../../crates/reader-go/src/relations.rs#L9)

Indirect: 18 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::entries`](entries.md) · approximate · path in the code · [`crates/reader-go/src/entries.rs:148`](../../../../crates/reader-go/src/entries.rs#L148)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__entries["module entries"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__relations["module relations"]:::this
  crate__ikarita_reader_go__entries -.-> crate__ikarita_reader_go__relations
  crate__ikarita_reader_go__relations -.-> crate__ikarita_model
  crate__ikarita_reader_go__relations -.-> crate__ikarita_reader_go__package
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
