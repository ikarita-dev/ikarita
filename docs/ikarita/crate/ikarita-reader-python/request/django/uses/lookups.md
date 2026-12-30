---
type: Part
title: "module ikarita-reader-python::request::django::uses::lookups"
description: "Finds the tables that a query of Django joins, from the names in filter, select_related and the others."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::lookups`

# module `ikarita-reader-python::request::django::uses::lookups`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/lookups.rs`](../../../../../../../crates/reader-python/src/request/django/uses/lookups.rs)

## What it does

The description file:

> Finds the tables that a query of Django joins, from the names in filter, select_related and the others.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The tables that a query joins: `filter(project__owner=user)`,
> `select_related("project")`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/lookups.rs:4`](../../../../../../../crates/reader-python/src/request/django/uses/lookups.rs#L4)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/lookups.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/lookups.rs#L7)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/lookups.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/lookups.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__uses__lookups["module lookups"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__lookups -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__uses__lookups -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__lookups -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
