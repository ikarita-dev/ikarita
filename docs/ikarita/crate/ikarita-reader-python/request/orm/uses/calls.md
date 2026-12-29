---
type: Part
title: "module ikarita-reader-python::request::orm::uses::calls"
description: "Reads the calls of a function for its uses of the tables: a query, a method of a session, and a method of a class or of a row."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::orm`](../../orm.md) › [module `ikarita-reader-python::request::orm::uses`](../uses.md) › module `ikarita-reader-python::request::orm::uses::calls`

# module `ikarita-reader-python::request::orm::uses::calls`

- Kind: module
- Code: [`crates/reader-python/src/request/orm/uses/calls.rs`](../../../../../../../crates/reader-python/src/request/orm/uses/calls.rs)

## What it does

The description file:

> Reads the calls of a function for its uses of the tables: a query, a method of a session, and a method of a class or of a row.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bae3522. The code changed after this text.

The doc comment:

> The calls of a function: a query, a method of a session, and a method of
> a class or of a row.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/orm/uses/calls.rs:4`](../../../../../../../crates/reader-python/src/request/orm/uses/calls.rs#L4)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/uses/calls.rs:6`](../../../../../../../crates/reader-python/src/request/orm/uses/calls.rs#L6)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/uses/calls.rs:7`](../../../../../../../crates/reader-python/src/request/orm/uses/calls.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__orm__uses__calls["module calls"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__orm__uses__calls -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__orm__uses__calls -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__uses__calls -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
