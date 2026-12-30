---
type: Part
title: "module ikarita-reader-python::request::django::uses::forms"
description: "What a form of Django and a serializer of its REST framework read and write by themselves: the rows of a choice, a serializer inside another one, and the row of `save()`."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::forms`

# module `ikarita-reader-python::request::django::uses::forms`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/forms.rs`](../../../../../../../crates/reader-python/src/request/django/uses/forms.rs)

## What it does

> What a form of Django and a serializer of its REST framework read and write
> by themselves: the rows of a choice, a serializer inside another one, and
> the row of `save()`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/forms.rs:5`](../../../../../../../crates/reader-python/src/request/django/uses/forms.rs#L5)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/forms.rs:10`](../../../../../../../crates/reader-python/src/request/django/uses/forms.rs#L10)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/forms.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/forms.rs#L7)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/forms.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/forms.rs#L8)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/forms.rs:11`](../../../../../../../crates/reader-python/src/request/django/uses/forms.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__forms["module forms"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__forms -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__uses__forms -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__forms -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses__forms -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__forms -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
