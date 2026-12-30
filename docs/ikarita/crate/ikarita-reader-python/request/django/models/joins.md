---
type: Part
title: "module ikarita-reader-python::request::django::models::joins"
description: "Reads the fields of a Django model: columns, relations with their other side, managers, and the table as SQL."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::models`](../models.md) › module `ikarita-reader-python::request::django::models::joins`

# module `ikarita-reader-python::request::django::models::joins`

- Kind: module
- Code: [`crates/reader-python/src/request/django/models/joins.rs`](../../../../../../../crates/reader-python/src/request/django/models/joins.rs)

## What it does

The description file:

> Reads the fields of a Django model: columns, relations with their other side, managers, and the table as SQL.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The fields of a model: its columns, its relations, the other side of each
> one, and its managers.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line · [`crates/reader-python/src/request/django/models/joins.rs:7`](../../../../../../../crates/reader-python/src/request/django/models/joins.rs#L7)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/models/joins.rs:5`](../../../../../../../crates/reader-python/src/request/django/models/joins.rs#L5)
- [module `ikarita-reader-python::request::orm`](../../orm.md) · approximate · `use` line · [`crates/reader-python/src/request/django/models/joins.rs:4`](../../../../../../../crates/reader-python/src/request/django/models/joins.rs#L4)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/models/joins.rs:8`](../../../../../../../crates/reader-python/src/request/django/models/joins.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__models__joins["module joins"]:::this
  crate__ikarita_reader_python__request__orm["module orm"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
