---
type: Part
title: "module ikarita-reader-python::request::texts"
description: "The fixed texts of the code (33k): each text that an expression can give, with a hole for each part that only the running program knows."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::texts`

# module `ikarita-reader-python::request::texts`

- Kind: module
- Code: [`crates/reader-python/src/request/texts.rs`](../../../../../crates/reader-python/src/request/texts.rs)

## What it does

> The fixed texts of the code (33k): each text that an expression can give,
> with a hole for each part that only the running program knows.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/texts.rs:6`](../../../../../crates/reader-python/src/request/texts.rs#L6)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/texts.rs:8`](../../../../../crates/reader-python/src/request/texts.rs#L8)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/texts.rs:9`](../../../../../crates/reader-python/src/request/texts.rs#L9)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__texts["module texts"]:::this
  crate__ikarita_reader_python__request__texts -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__texts -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__texts -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
