---
type: Part
title: "module ikarita-reader-python::request::outline::body"
description: "The statements of a function: the names that it binds, and what it runs."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::outline`](../outline.md) › module `ikarita-reader-python::request::outline::body`

# module `ikarita-reader-python::request::outline::body`

- Kind: module
- Code: [`crates/reader-python/src/request/outline/body.rs`](../../../../../../crates/reader-python/src/request/outline/body.rs)

## What it does

> The statements of a function: the names that it binds, and what it runs.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:11`](../../../../../../crates/reader-python/src/request/outline/body.rs#L11)
- [module `ikarita-reader-python::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:7`](../../../../../../crates/reader-python/src/request/outline/body.rs#L7)
- [module `ikarita-reader-python::request::outline::given`](given.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:8`](../../../../../../crates/reader-python/src/request/outline/body.rs#L8)
- [module `ikarita-reader-python::request::outline::guards`](guards.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:9`](../../../../../../crates/reader-python/src/request/outline/body.rs#L9)

## Used by

- [module `ikarita-reader-python::request::outline::expr`](expr.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/expr.rs:5`](../../../../../../crates/reader-python/src/request/outline/expr.rs#L5)
- [module `ikarita-reader-python::request::outline::file`](file.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/file.rs:7`](../../../../../../crates/reader-python/src/request/outline/file.rs#L7)
- [module `ikarita-reader-python::request::outline::given`](given.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/given.rs:8`](../../../../../../crates/reader-python/src/request/outline/given.rs#L8)
- [module `ikarita-reader-python::request::outline::guards`](guards.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/guards.rs:8`](../../../../../../crates/reader-python/src/request/outline/guards.rs#L8)
- [module `ikarita-reader-python::request::outline::set`](set.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/set.rs:5`](../../../../../../crates/reader-python/src/request/outline/set.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__request__outline__body["module body"]:::this
  crate__ikarita_reader_python__request__outline__expr["module expr"]
  crate__ikarita_reader_python__request__outline__file["module file"]
  crate__ikarita_reader_python__request__outline__given["module given"]
  crate__ikarita_reader_python__request__outline__guards["module guards"]
  crate__ikarita_reader_python__request__outline__set["module set"]
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__expr
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__given
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__guards
  crate__ikarita_reader_python__request__outline__expr -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__file -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__guards -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__set -.-> crate__ikarita_reader_python__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
