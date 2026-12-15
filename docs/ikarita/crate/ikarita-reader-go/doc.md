---
type: Part
title: "module ikarita-reader-go::doc"
description: "The doc comment of one Go file (05b, \"Descriptions\", steps 2 to 4): the comment groups before the package clause, the group just before it, and its text by the rules of Go."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::doc`

# module `ikarita-reader-go::doc`

- Kind: module
- Code: [`crates/reader-go/src/doc.rs`](../../../../crates/reader-go/src/doc.rs)

## What it does

> The doc comment of one Go file (05b, "Descriptions", steps 2 to 4):
> the comment groups before the package clause, the group just before
> it, and its text by the rules of Go.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:7`](../../../../crates/reader-go/src/parse.rs#L7)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__doc["module doc"]:::this
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__doc
  classDef this stroke-width:3px
```
