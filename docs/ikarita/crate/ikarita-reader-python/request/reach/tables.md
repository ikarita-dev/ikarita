---
type: Part
title: "module ikarita-reader-python::request::reach::tables"
description: "The tables of the SQL text of a function (33k)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::reach`](../reach.md) › module `ikarita-reader-python::request::reach::tables`

# module `ikarita-reader-python::request::reach::tables`

- Kind: module
- Code: [`crates/reader-python/src/request/reach/tables.rs`](../../../../../../crates/reader-python/src/request/reach/tables.rs)

## What it does

> The tables of the SQL text of a function (33k).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/request/reach/tables.rs:3`](../../../../../../crates/reader-python/src/request/reach/tables.rs#L3)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/tables.rs:6`](../../../../../../crates/reader-python/src/request/reach/tables.rs#L6)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/tables.rs:7`](../../../../../../crates/reader-python/src/request/reach/tables.rs#L7)

## Used by

- [module `ikarita-reader-python::request::reach::said`](said.md) · approximate · `use` line · [`crates/reader-python/src/request/reach/said.rs:9`](../../../../../../crates/reader-python/src/request/reach/said.rs#L9)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__reach__said["module said"]
  crate__ikarita_reader_python__request__reach__tables["module tables"]:::this
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__reach__tables
  crate__ikarita_reader_python__request__reach__tables -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__tables -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__tables -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
