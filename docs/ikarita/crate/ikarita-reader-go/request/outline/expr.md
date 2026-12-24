---
type: Part
title: "module ikarita-reader-go::request::outline::expr"
description: "The expressions of a function body."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-go`](../../../ikarita-reader-go.md) › [module `ikarita-reader-go::request`](../../request.md) › [module `ikarita-reader-go::request::outline`](../outline.md) › module `ikarita-reader-go::request::outline::expr`

# module `ikarita-reader-go::request::outline::expr`

- Kind: module
- Code: [`crates/reader-go/src/request/outline/expr.rs`](../../../../../../crates/reader-go/src/request/outline/expr.rs)

## What it does

> The expressions of a function body.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · 1 relation of a part inside · [`crates/reader-go/src/request/outline/expr.rs:38`](../../../../../../crates/reader-go/src/request/outline/expr.rs#L38)
- [module `ikarita-reader-go::patterns`](../../patterns.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/expr.rs:10`](../../../../../../crates/reader-go/src/request/outline/expr.rs#L10)
- [module `ikarita-reader-go::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/expr.rs:7`](../../../../../../crates/reader-go/src/request/outline/expr.rs#L7)
- [module `ikarita-reader-go::request::outline::types`](types.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/expr.rs:8`](../../../../../../crates/reader-go/src/request/outline/expr.rs#L8)

## Used by

- [module `ikarita-reader-go::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-go/src/request/outline/body.rs:8`](../../../../../../crates/reader-go/src/request/outline/body.rs#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_go__patterns["module patterns"]:::outside
  crate__ikarita_reader_go__request__outline__body["module body"]
  crate__ikarita_reader_go__request__outline__expr["module expr"]:::this
  crate__ikarita_reader_go__request__outline__types["module types"]
  crate__ikarita_reader_go__request__outline__body -.-> crate__ikarita_reader_go__request__outline__expr
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_model
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__patterns
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__request__outline__body
  crate__ikarita_reader_go__request__outline__expr -.-> crate__ikarita_reader_go__request__outline__types
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
