---
type: Part
title: "module ikarita-reader-go::request::outline::body"
description: "The steps of a function body: its variables, its statements and its expressions."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::outline`](../outline.md) › module `ikarita-reader-go::request::outline::body`

# module `ikarita-reader-go::request::outline::body`

- Kind: module
- Code: [`crates/reader-go/src/request/outline/body.rs`](../../../../../../crates/reader-go/src/request/outline/body.rs)

## What it does

> The steps of a function body: its variables, its statements and its
> expressions.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-go::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/body.rs:11`](../../../../../../crates/reader-go/src/request/outline/body.rs#L11)
- [module `ikarita-reader-go::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/body.rs:8`](../../../../../../crates/reader-go/src/request/outline/body.rs#L8)
- [module `ikarita-reader-go::request::outline::types`](types.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/body.rs:9`](../../../../../../crates/reader-go/src/request/outline/body.rs#L9)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-go::request::outline::calls`](calls.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/calls.rs:5`](../../../../../../crates/reader-go/src/request/outline/calls.rs#L5)
- [module `ikarita-reader-go::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/expr.rs:7`](../../../../../../crates/reader-go/src/request/outline/expr.rs#L7)
- [module `ikarita-reader-go::request::outline::file`](file.md) · approximate · `use` line, path in the code · [`crates/reader-go/src/request/outline/file.rs:5`](../../../../../../crates/reader-go/src/request/outline/file.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__outline__body["module body"]:::this
  crate__ikarita_reader_go__request__outline__calls["module calls"]
  crate__ikarita_reader_go__request__outline__expr["module expr"]
  crate__ikarita_reader_go__request__outline__file["module file"]
  crate__ikarita_reader_go__request__outline__types["module types"]
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__request__outline__expr
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__request__outline__types
  crate__ikarita_reader_go__request__outline__calls -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__file -.-> crate__ikarita_reader_go__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
