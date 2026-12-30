---
type: Part
title: "module ikarita-reader-python::request::django::gone"
description: "Says which other rows go or change when Django removes a row: on_delete, the tables between two models, and generic relations."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::gone`

# module `ikarita-reader-python::request::django::gone`

- Kind: module
- Code: [`crates/reader-python/src/request/django/gone.rs`](../../../../../../crates/reader-python/src/request/django/gone.rs)

## What it does

The description file:

> Says which other rows go or change when Django removes a row: on_delete, the tables between two models, and generic relations.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The rows that Django removes or changes when a row goes: `on_delete`, the
> tables between two models, and `GenericRelation`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/gone.rs:6`](../../../../../../crates/reader-python/src/request/django/gone.rs#L6)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line · [`crates/reader-python/src/request/django/gone.rs:9`](../../../../../../crates/reader-python/src/request/django/gone.rs#L9)
- [module `ikarita-reader-python::request::django::models`](models.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/gone.rs:10`](../../../../../../crates/reader-python/src/request/django/gone.rs#L10)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__gone["module gone"]:::this
  crate__ikarita_reader_python__request__django__models["module models"]
  crate__ikarita_reader_python__request__django__gone -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__gone -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__gone -.-> crate__ikarita_reader_python__request__django__models
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
