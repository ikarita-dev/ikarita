---
type: Part
title: "module ikarita-reader-python::request::django::uses::starts"
description: "The start of a query of Django, and the last call of its chain: it says if the query reads its rows (33m)."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::starts`

# module `ikarita-reader-python::request::django::uses::starts`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/starts.rs`](../../../../../../../crates/reader-python/src/request/django/uses/starts.rs)

## What it does

> The start of a query of Django, and the last call of its chain: it says if
> the query reads its rows (33m).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/starts.rs:4`](../../../../../../../crates/reader-python/src/request/django/uses/starts.rs#L4)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/starts.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/starts.rs#L8)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/starts.rs:6`](../../../../../../../crates/reader-python/src/request/django/uses/starts.rs#L6)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/starts.rs:9`](../../../../../../../crates/reader-python/src/request/django/uses/starts.rs#L9)

## Used by

- [module `ikarita-reader-python::request::django::uses::writes`](writes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/writes.rs:6`](../../../../../../../crates/reader-python/src/request/django/uses/writes.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__starts["module starts"]:::this
  crate__ikarita_reader_python__request__django__uses__writes["module writes"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__starts -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__uses__starts -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__starts -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__starts -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__uses__writes -.-> crate__ikarita_reader_python__request__django__uses__starts
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
