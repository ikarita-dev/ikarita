---
type: Part
title: "module ikarita-reader-go::request::outline::declared"
description: "The types that a file declares."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::outline`](../outline.md) › module `ikarita-reader-go::request::outline::declared`

# module `ikarita-reader-go::request::outline::declared`

- Kind: module
- Code: [`crates/reader-go/src/request/outline/declared.rs`](../../../../../../crates/reader-go/src/request/outline/declared.rs)

## What it does

> The types that a file declares.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/declared.rs:7`](../../../../../../crates/reader-go/src/request/outline/declared.rs#L7)
- [module `ikarita-reader-go::request::outline::types`](types.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/declared.rs:5`](../../../../../../crates/reader-go/src/request/outline/declared.rs#L5)

## Used by

- [module `ikarita-reader-go::request::outline::file`](file.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/file.rs:7`](../../../../../../crates/reader-go/src/request/outline/file.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__outline__declared["module declared"]:::this
  crate__ikarita_reader_go__request__outline__file["module file"]
  crate__ikarita_reader_go__request__outline__types["module types"]
  crate__ikarita_reader_go__request__outline__declared -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__declared -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__declared
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
