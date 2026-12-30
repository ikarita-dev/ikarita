---
type: Part
title: "module ikarita-reader-python::request::django::uses::held"
description: "A form asks if the table has its row: `if self.instance.pk` (D1161)."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::held`

# module `ikarita-reader-python::request::django::uses::held`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/held.rs`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs)

## What it does

> A form asks if the table has its row: `if self.instance.pk` (D1161). The
> view that makes the form knows it: `ShopForm(request.POST, instance=shop)`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/held.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs#L8)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/held.rs:4`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs#L4)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/held.rs:5`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs#L5)
- [module `ikarita-reader-python::request::django::uses::flags`](flags.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/held.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs#L7)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/held.rs:9`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__flags["module flags"]
  crate__ikarita_reader_python__request__django__uses__held["module held"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__held -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__held -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses__held -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__held -.-> crate__ikarita_reader_python__request__django__uses__flags
  crate__ikarita_reader_python__request__django__uses__held -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
