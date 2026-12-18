---
type: Part
title: "module ikarita-reader-go::parse"
description: "The parse of one Go file with `tree-sitter-go` (05a, \"Rules for the whole reader\"): a parse only, with no type-check."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::parse`

# module `ikarita-reader-go::parse`

- Kind: module
- Code: [`crates/reader-go/src/parse.rs`](../../../../crates/reader-go/src/parse.rs)

## What it does

> The parse of one Go file with `tree-sitter-go` (05a, "Rules for the
> whole reader"): a parse only, with no type-check. A file that is not
> UTF-8, or whose tree has an error, does not parse.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::address`](address.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:7`](../../../../crates/reader-go/src/parse.rs#L7)
- [module `ikarita-reader-go::doc`](doc.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:8`](../../../../crates/reader-go/src/parse.rs#L8)
- [module `ikarita-reader-go::env`](env.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/parse.rs:9`](../../../../crates/reader-go/src/parse.rs#L9)
- [module `ikarita-reader-go::literal`](literal.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:10`](../../../../crates/reader-go/src/parse.rs#L10)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · path in the code · [`crates/reader-go/src/parse.rs:88`](../../../../crates/reader-go/src/parse.rs#L88)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-go::address`](address.md) · approximate · `use` line · [`crates/reader-go/src/address.rs:15`](../../../../crates/reader-go/src/address.rs#L15)
- [module `ikarita-reader-go::child`](child.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/child.rs:19`](../../../../crates/reader-go/src/child.rs#L19)
- [module `ikarita-reader-go::env`](env.md) · approximate · `use` line · [`crates/reader-go/src/env.rs:8`](../../../../crates/reader-go/src/env.rs#L8)
- [module `ikarita-reader-go::package`](package.md) · approximate · `use` line · [`crates/reader-go/src/package.rs:12`](../../../../crates/reader-go/src/package.rs#L12)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-go/src/patterns.rs:20`](../../../../crates/reader-go/src/patterns.rs#L20)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__address["module address"]
  crate__ikarita_reader_go__child["module child"]
  crate__ikarita_reader_go__doc["module doc"]
  crate__ikarita_reader_go__env["module env"]
  crate__ikarita_reader_go__literal["module literal"]
  crate__ikarita_reader_go__package["module package"]
  crate__ikarita_reader_go__parse["module parse"]:::this
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__address -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__child -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__env -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__package -.-> crate__ikarita_reader_go__parse
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__address
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__doc
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__env
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__parse
  classDef this stroke-width:3px
```
