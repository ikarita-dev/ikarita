---
type: Part
title: "module ikarita-reader-go::request::outline::types"
description: "The types as the code writes them, and the lists of parameters."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::outline`](../outline.md) › module `ikarita-reader-go::request::outline::types`

# module `ikarita-reader-go::request::outline::types`

- Kind: module
- Code: [`crates/reader-go/src/request/outline/types.rs`](../../../../../../crates/reader-go/src/request/outline/types.rs)

## What it does

> The types as the code writes them, and the lists of parameters.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../../patterns.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/types.rs:6`](../../../../../../crates/reader-go/src/request/outline/types.rs#L6)

## Used by

- [module `ikarita-reader-go::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/body.rs:9`](../../../../../../crates/reader-go/src/request/outline/body.rs#L9)
- [module `ikarita-reader-go::request::outline::declared`](declared.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/declared.rs:5`](../../../../../../crates/reader-go/src/request/outline/declared.rs#L5)
- [module `ikarita-reader-go::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/expr.rs:8`](../../../../../../crates/reader-go/src/request/outline/expr.rs#L8)
- [module `ikarita-reader-go::request::outline::file`](file.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/file.rs:6`](../../../../../../crates/reader-go/src/request/outline/file.rs#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__outline__body["module body"]
  crate__ikarita_reader_go__request__outline__declared["module declared"]
  crate__ikarita_reader_go__request__outline__expr["module expr"]
  crate__ikarita_reader_go__request__outline__file["module file"]
  crate__ikarita_reader_go__request__outline__types["module types"]:::this
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__declared -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__types -.-> crate__ikarita_reader_go__patterns
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
