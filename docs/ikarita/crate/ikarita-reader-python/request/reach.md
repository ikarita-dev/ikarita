---
type: Part
title: "module ikarita-reader-python::request::reach"
description: "What a request can reach from the function that answers it (33k): the functions, and the tables of the SQL text of each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::reach`

# module `ikarita-reader-python::request::reach`

- Kind: module
- Code: [`crates/reader-python/src/request/reach.rs`](../../../../../crates/reader-python/src/request/reach.rs)

## What it does

> What a request can reach from the function that answers it (33k): the
> functions, and the tables of the SQL text of each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/request/reach.rs:8`](../../../../../crates/reader-python/src/request/reach.rs#L8)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach.rs:10`](../../../../../crates/reader-python/src/request/reach.rs#L10)
- [module `ikarita-reader-python::request::depends`](depends.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach.rs:11`](../../../../../crates/reader-python/src/request/reach.rs#L11)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach.rs:12`](../../../../../crates/reader-python/src/request/reach.rs#L12)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__depends["module depends"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__reach["module reach"]:::this
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__depends
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
