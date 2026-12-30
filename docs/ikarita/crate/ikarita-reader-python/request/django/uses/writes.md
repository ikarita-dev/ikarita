---
type: Part
title: "module ikarita-reader-python::request::django::uses::writes"
description: "Finds the calls that change rows in a Django app: save, create, update, delete, a relation, a form and login."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::writes`

# module `ikarita-reader-python::request::django::uses::writes`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/writes.rs`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs)

## What it does

The description file:

> Finds the calls that change rows in a Django app: save, create, update, delete, a relation, a form and login.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The calls that change rows, and the functions of Django with a row.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/writes.rs:3`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs#L3)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/writes.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs#L8)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/writes.rs:5`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs#L5)
- [module `ikarita-reader-python::request::django::uses::starts`](starts.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/writes.rs:6`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs#L6)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/writes.rs:9`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__starts["module starts"]
  crate__ikarita_reader_python__request__django__uses__writes["module writes"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__writes -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__uses__writes -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__writes -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__writes -.-> crate__ikarita_reader_python__request__django__uses__starts
  crate__ikarita_reader_python__request__django__uses__writes -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
