---
type: Part
title: "module ikarita-reader-python::request::django::uses::others"
description: "The other rows of the row of a form: the tags of an item."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::others`

# module `ikarita-reader-python::request::django::uses::others`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/others.rs`](../../../../../../../crates/reader-python/src/request/django/uses/others.rs)

## What it does

> The other rows of the row of a form: the tags of an item. A form shows the
> ones that are there, and `save_m2m()` writes the ones that a person gives.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/others.rs:4`](../../../../../../../crates/reader-python/src/request/django/uses/others.rs#L4)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/others.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/others.rs#L8)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/others.rs:6`](../../../../../../../crates/reader-python/src/request/django/uses/others.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__uses__others["module others"]:::this
  crate__ikarita_reader_python__request__django__uses__others -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__uses__others -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__others -.-> crate__ikarita_reader_python__request__django__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
