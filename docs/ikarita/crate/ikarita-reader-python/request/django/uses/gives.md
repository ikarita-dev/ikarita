---
type: Part
title: "module ikarita-reader-python::request::django::uses::gives"
description: "The values that a view gives to its form: `kwargs[\"timer\"] = …` in `get_form_kwargs`."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::gives`

# module `ikarita-reader-python::request::django::uses::gives`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/gives.rs`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs)

## What it does

> The values that a view gives to its form: `kwargs["timer"] = …` in
> `get_form_kwargs`. The lines of the form that wait for such a value are of
> the addresses of this view (D1168).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/gives.rs:11`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs#L11)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/gives.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs#L7)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/gives.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs#L8)
- [module `ikarita-reader-python::request::django::uses::flags`](flags.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/gives.rs:9`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs#L9)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/gives.rs:12`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs#L12)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__flags["module flags"]
  crate__ikarita_reader_python__request__django__uses__gives["module gives"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__gives -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__gives -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses__gives -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__gives -.-> crate__ikarita_reader_python__request__django__uses__flags
  crate__ikarita_reader_python__request__django__uses__gives -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
