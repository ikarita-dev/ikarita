---
type: Part
title: "module ikarita-reader-go::request::outline::file"
description: "The outline of a file: its declarations, one after the other."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::outline`](../outline.md) › module `ikarita-reader-go::request::outline::file`

# module `ikarita-reader-go::request::outline::file`

- Kind: module
- Code: [`crates/reader-go/src/request/outline/file.rs`](../../../../../../crates/reader-go/src/request/outline/file.rs)

## What it does

> The outline of a file: its declarations, one after the other.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/file.rs:8`](../../../../../../crates/reader-go/src/request/outline/file.rs#L8)
- [module `ikarita-reader-go::request::outline::body`](body.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/file.rs:5`](../../../../../../crates/reader-go/src/request/outline/file.rs#L5)
- [module `ikarita-reader-go::request::outline::declared`](declared.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/file.rs:7`](../../../../../../crates/reader-go/src/request/outline/file.rs#L7)
- [module `ikarita-reader-go::request::outline::types`](types.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/file.rs:6`](../../../../../../crates/reader-go/src/request/outline/file.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__outline__body["module body"]
  crate__ikarita_reader_go__request__outline__declared["module declared"]
  crate__ikarita_reader_go__request__outline__file["module file"]:::this
  crate__ikarita_reader_go__request__outline__types["module types"]
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__declared
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__types
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
