---
type: Part
title: "module ikarita-reader-python::request::django::uses::holds"
description: "The lines of a function that a request does not run: they are for another action of the view, or only for a new row (D1159)."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::holds`

# module `ikarita-reader-python::request::django::uses::holds`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/holds.rs`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs)

## What it does

> The lines of a function that a request does not run: they are for another
> action of the view, or only for a new row (D1159).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/holds.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs#L8)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/holds.rs:4`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs#L4)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/holds.rs:5`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs#L5)
- [module `ikarita-reader-python::request::django::uses::calls`](calls.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/holds.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs#L7)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/holds.rs:9`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__calls["module calls"]
  crate__ikarita_reader_python__request__django__uses__holds["module holds"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__holds -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__holds -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses__holds -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__holds -.-> crate__ikarita_reader_python__request__django__uses__calls
  crate__ikarita_reader_python__request__django__uses__holds -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
