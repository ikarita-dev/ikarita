---
type: Part
title: "module ikarita-reader-python::request::django::kinds::views"
description: "The values that Django puts in a view, in a form and in a serializer: `self.object`, `self.get_queryset()`, the `serializer` of `perform_create`."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::kinds`](../kinds.md) › module `ikarita-reader-python::request::django::kinds::views`

# module `ikarita-reader-python::request::django::kinds::views`

- Kind: module
- Code: [`crates/reader-python/src/request/django/kinds/views.rs`](../../../../../../../crates/reader-python/src/request/django/kinds/views.rs)

## What it does

> The values that Django puts in a view, in a form and in a serializer:
> `self.object`, `self.get_queryset()`, the `serializer` of `perform_create`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line · [`crates/reader-python/src/request/django/kinds/views.rs:6`](../../../../../../../crates/reader-python/src/request/django/kinds/views.rs#L6)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/views.rs:4`](../../../../../../../crates/reader-python/src/request/django/kinds/views.rs#L4)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/views.rs:7`](../../../../../../../crates/reader-python/src/request/django/kinds/views.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds__views["module views"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__kinds__views -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__views -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__views -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
