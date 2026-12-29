---
type: Part
title: "module ikarita-reader-python::request::schema"
description: "The tables that the repository makes, with the place of each one (33d, 36b)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::schema`

# module `ikarita-reader-python::request::schema`

- Kind: module
- Code: [`crates/reader-python/src/request/schema.rs`](../../../../../crates/reader-python/src/request/schema.rs)

## What it does

> The tables that the repository makes, with the place of each one (33d, 36b).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/request/schema.rs:5`](../../../../../crates/reader-python/src/request/schema.rs#L5)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line · [`crates/reader-python/src/request/schema.rs:9`](../../../../../crates/reader-python/src/request/schema.rs#L9)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/schema.rs:10`](../../../../../crates/reader-python/src/request/schema.rs#L10)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/schema.rs:11`](../../../../../crates/reader-python/src/request/schema.rs#L11)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__orm["module orm"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__schema["module schema"]:::this
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
