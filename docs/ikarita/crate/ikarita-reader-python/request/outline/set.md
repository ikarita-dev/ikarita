---
type: Part
title: "module ikarita-reader-python::request::outline::set"
description: "The names that get a value: an assignment, a `:=` and the names of a `for`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::outline`](../outline.md) › module `ikarita-reader-python::request::outline::set`

# module `ikarita-reader-python::request::outline::set`

- Kind: module
- Code: [`crates/reader-python/src/request/outline/set.rs`](../../../../../../crates/reader-python/src/request/outline/set.rs)

## What it does

> The names that get a value: an assignment, a `:=` and the names of a `for`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/set.rs:7`](../../../../../../crates/reader-python/src/request/outline/set.rs#L7)
- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/set.rs:5`](../../../../../../crates/reader-python/src/request/outline/set.rs#L5)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__request__outline__body["module body"]
  crate__ikarita_reader_python__request__outline__set["module set"]:::this
  crate__ikarita_reader_python__request__outline__set -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__set -.-> crate__ikarita_reader_python__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
