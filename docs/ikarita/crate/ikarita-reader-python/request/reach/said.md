---
type: Part
title: "module ikarita-reader-python::request::reach::said"
description: "What the code says of the text of a query (33k): the text, nothing, or who says it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::reach`](../reach.md) › module `ikarita-reader-python::request::reach::said`

# module `ikarita-reader-python::request::reach::said`

- Kind: module
- Code: [`crates/reader-python/src/request/reach/said.rs`](../../../../../../crates/reader-python/src/request/reach/said.rs)

## What it does

> What the code says of the text of a query (33k): the text, nothing, or who
> says it.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/reach/said.rs:4`](../../../../../../crates/reader-python/src/request/reach/said.rs#L4)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/said.rs:6`](../../../../../../crates/reader-python/src/request/reach/said.rs#L6)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/said.rs:7`](../../../../../../crates/reader-python/src/request/reach/said.rs#L7)
- [module `ikarita-reader-python::request::reach::tables`](tables.md) · approximate · `use` line · [`crates/reader-python/src/request/reach/said.rs:9`](../../../../../../crates/reader-python/src/request/reach/said.rs#L9)

## Used by

- [module `ikarita-reader-python::request::reach::unread`](unread.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/unread.rs:12`](../../../../../../crates/reader-python/src/request/reach/unread.rs#L12)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__reach__said["module said"]:::this
  crate__ikarita_reader_python__request__reach__tables["module tables"]
  crate__ikarita_reader_python__request__reach__unread["module unread"]
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__reach__tables
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__reach__said
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
