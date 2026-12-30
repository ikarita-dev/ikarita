---
type: Part
title: "module ikarita-reader-python::request::outline::guards"
description: "The lines that run only for some requests: `if self.action == \"list\"`, and `if created` in a function that hears a signal (D1159)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::outline`](../outline.md) › module `ikarita-reader-python::request::outline::guards`

# module `ikarita-reader-python::request::outline::guards`

- Kind: module
- Code: [`crates/reader-python/src/request/outline/guards.rs`](../../../../../../crates/reader-python/src/request/outline/guards.rs)

## What it does

> The lines that run only for some requests: `if self.action == "list"`, and
> `if created` in a function that hears a signal (D1159).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/guards.rs:9`](../../../../../../crates/reader-python/src/request/outline/guards.rs#L9)
- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/guards.rs:8`](../../../../../../crates/reader-python/src/request/outline/guards.rs#L8)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::outline::body`](body.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/body.rs:9`](../../../../../../crates/reader-python/src/request/outline/body.rs#L9)
- [module `ikarita-reader-python::request::outline::given`](given.md) · approximate · `use` line · [`crates/reader-python/src/request/outline/given.rs:9`](../../../../../../crates/reader-python/src/request/outline/given.rs#L9)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__request__outline__body["module body"]
  crate__ikarita_reader_python__request__outline__given["module given"]
  crate__ikarita_reader_python__request__outline__guards["module guards"]:::this
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__guards
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__request__outline__guards
  crate__ikarita_reader_python__request__outline__guards -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__guards -.-> crate__ikarita_reader_python__request__outline__body
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
