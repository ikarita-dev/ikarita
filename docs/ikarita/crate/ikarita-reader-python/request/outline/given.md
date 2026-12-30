---
type: Part
title: "module ikarita-reader-python::request::outline::given"
description: "The values that only some callers give: `timer = kwargs.get(\"timer\", None)`."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::outline`](../outline.md) › module `ikarita-reader-python::request::outline::given`

# module `ikarita-reader-python::request::outline::given`

- Kind: module
- Code: [`crates/reader-python/src/request/outline/given.rs`](../../../../../../crates/reader-python/src/request/outline/given.rs)

## What it does

> The values that only some callers give: `timer = kwargs.get("timer", None)`.
> The map does not know which caller gives one, so the lines that wait for it
> are of no request (D1159).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/given.rs:10`](../../../../../../crates/reader-python/src/request/outline/given.rs#L10)
- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/given.rs:8`](../../../../../../crates/reader-python/src/request/outline/given.rs#L8)
- [module `ikarita-reader-python::request::outline::guards`](guards.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/given.rs:9`](../../../../../../crates/reader-python/src/request/outline/given.rs#L9)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:8`](../../../../../../crates/reader-python/src/request/outline/body.rs#L8)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__request__outline__body["module body"]
  crate__ikarita_reader_python__request__outline__given["module given"]:::this
  crate__ikarita_reader_python__request__outline__guards["module guards"]
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__given
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__request__outline__guards
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
