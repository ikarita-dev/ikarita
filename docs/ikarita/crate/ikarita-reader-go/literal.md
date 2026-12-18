---
type: Part
title: "module ikarita-reader-go::literal"
description: "The value of a Go string literal (05a, \"Rules for the whole reader\"): an `interpreted_string_literal` or a `raw_string_literal`, decoded by the rules of Go."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-go`](../ikarita-reader-go.md) › module `ikarita-reader-go::literal`

# module `ikarita-reader-go::literal`

- Kind: module
- Code: [`crates/reader-go/src/literal.rs`](../../../../crates/reader-go/src/literal.rs)

## What it does

> The value of a Go string literal (05a, "Rules for the whole reader"):
> an `interpreted_string_literal` or a `raw_string_literal`, decoded by
> the rules of Go.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-go::address`](address.md) · approximate · `use` line · [`crates/reader-go/src/address.rs:14`](../../../../crates/reader-go/src/address.rs#L14)
- [module `ikarita-reader-go::env`](env.md) · approximate · `use` line · [`crates/reader-go/src/env.rs:7`](../../../../crates/reader-go/src/env.rs#L7)
- [module `ikarita-reader-go::parse`](parse.md) · approximate · `use` line · [`crates/reader-go/src/parse.rs:10`](../../../../crates/reader-go/src/parse.rs#L10)
- [module `ikarita-reader-go::patterns`](patterns.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/patterns/node.rs:8`](../../../../crates/reader-go/src/patterns/node.rs#L8)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__address["module address"]
  crate__ikarita_reader_go__env["module env"]
  crate__ikarita_reader_go__literal["module literal"]:::this
  crate__ikarita_reader_go__parse["module parse"]
  crate__ikarita_reader_go__patterns["module patterns"]
  crate__ikarita_reader_go__address -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__env -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__parse -.-> crate__ikarita_reader_go__literal
  crate__ikarita_reader_go__patterns -.-> crate__ikarita_reader_go__literal
  classDef this stroke-width:3px
```
