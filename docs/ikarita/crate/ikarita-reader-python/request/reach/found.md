---
type: Part
title: "module ikarita-reader-python::request::reach::found"
description: "What all the functions of the requests reach, and the views of Django that are classes (33m): each one has a stop for each method or action."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::reach`](../reach.md) › module `ikarita-reader-python::request::reach::found`

# module `ikarita-reader-python::request::reach::found`

- Kind: module
- Code: [`crates/reader-python/src/request/reach/found.rs`](../../../../../../crates/reader-python/src/request/reach/found.rs)

## What it does

> What all the functions of the requests reach, and the views of Django that
> are classes (33m): each one has a stop for each method or action.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/found.rs:6`](../../../../../../crates/reader-python/src/request/reach/found.rs#L6)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line · [`crates/reader-python/src/request/reach/found.rs:9`](../../../../../../crates/reader-python/src/request/reach/found.rs#L9)
- [module `ikarita-reader-python::request::reach::orm`](orm.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/found.rs:8`](../../../../../../crates/reader-python/src/request/reach/found.rs#L8)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__reach__found["module found"]:::this
  crate__ikarita_reader_python__request__reach__orm["module orm"]
  crate__ikarita_reader_python__request__reach__found -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__found -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__found -.-> crate__ikarita_reader_python__request__reach__orm
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
