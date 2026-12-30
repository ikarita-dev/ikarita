---
type: Part
title: "module ikarita-reader-python::request::outline::expr"
description: "One expression of the syntax tree as a small one."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::outline`](../outline.md) › module `ikarita-reader-python::request::outline::expr`

# module `ikarita-reader-python::request::outline::expr`

- Kind: module
- Code: [`crates/reader-python/src/request/outline/expr.rs`](../../../../../../crates/reader-python/src/request/outline/expr.rs)

## What it does

> One expression of the syntax tree as a small one.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/expr.rs:7`](../../../../../../crates/reader-python/src/request/outline/expr.rs#L7)
- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/expr.rs:5`](../../../../../../crates/reader-python/src/request/outline/expr.rs#L5)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:7`](../../../../../../crates/reader-python/src/request/outline/body.rs#L7)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__request__outline__body["module body"]
  crate__ikarita_reader_python__request__outline__expr["module expr"]:::this
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__expr
  crate__ikarita_reader_python__request__outline__expr -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__expr -.-> crate__ikarita_reader_python__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
