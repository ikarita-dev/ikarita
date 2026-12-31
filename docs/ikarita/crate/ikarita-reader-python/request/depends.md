---
type: Part
title: "module ikarita-reader-python::request::depends"
description: "`Depends(get_db)` of FastAPI: code that runs before the one of a route."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::depends`

# module `ikarita-reader-python::request::depends`

- Kind: module
- Code: [`crates/reader-python/src/request/depends.rs`](../../../../../crates/reader-python/src/request/depends.rs)

## What it does

> `Depends(get_db)` of FastAPI: code that runs before the one of a route.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/depends.rs:3`](../../../../../crates/reader-python/src/request/depends.rs#L3)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::request::code`](code.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/code/types.rs:105`](../../../../../crates/reader-python/src/request/code/types.rs#L105)
- [module `ikarita-reader-python::request::reach`](reach.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/reach/values.rs:7`](../../../../../crates/reader-python/src/request/reach/values.rs#L7)

Indirect: 9 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__depends["module depends"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__reach["module reach"]
  crate__ikarita_reader_python__request__code -.-> crate__ikarita_reader_python__request__depends
  crate__ikarita_reader_python__request__depends -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__depends
  classDef this stroke-width:3px
```
