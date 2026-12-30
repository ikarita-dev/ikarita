---
type: Part
title: "module ikarita-reader-python::request::django::models::names"
description: "Gives the name of the app of a Django model, and finds the model that a text or a name of the code says."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::models`](../models.md) › module `ikarita-reader-python::request::django::models::names`

# module `ikarita-reader-python::request::django::models::names`

- Kind: module
- Code: [`crates/reader-python/src/request/django/models/names.rs`](../../../../../../../crates/reader-python/src/request/django/models/names.rs)

## What it does

The description file:

> Gives the name of the app of a Django model, and finds the model that a text or a name of the code says.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a.

The doc comment:

> The name of the app of a model, the class `Meta`, and the model that a
> name of the code or a text is.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/models/names.rs:8`](../../../../../../../crates/reader-python/src/request/django/models/names.rs#L8)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/models/names.rs:6`](../../../../../../../crates/reader-python/src/request/django/models/names.rs#L6)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/models/names.rs:9`](../../../../../../../crates/reader-python/src/request/django/models/names.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__models__names["module names"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__models__names -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__models__names -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models__names -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
