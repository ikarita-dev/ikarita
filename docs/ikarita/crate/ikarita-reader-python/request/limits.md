---
type: Part
title: "module ikarita-reader-python::request::limits"
description: "What the path of a request in a Python app leaves out (33k): the words for each App, so that a table that the map cannot name is never silent."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::limits`

# module `ikarita-reader-python::request::limits`

- Kind: module
- Code: [`crates/reader-python/src/request/limits.rs`](../../../../../crates/reader-python/src/request/limits.rs)

## What it does

> What the path of a request in a Python app leaves out (33k): the words for
> each App, so that a table that the map cannot name is never silent.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/limits.rs:6`](../../../../../crates/reader-python/src/request/limits.rs#L6)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line · [`crates/reader-python/src/request/limits.rs:9`](../../../../../crates/reader-python/src/request/limits.rs#L9)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · `use` line · [`crates/reader-python/src/request/limits.rs:10`](../../../../../crates/reader-python/src/request/limits.rs#L10)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/limits.rs:11`](../../../../../crates/reader-python/src/request/limits.rs#L11)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__limits["module limits"]:::this
  crate__ikarita_reader_python__request__orm["module orm"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__limits -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__limits -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__limits -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__limits -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
