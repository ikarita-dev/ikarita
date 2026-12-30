---
type: Part
title: "module ikarita-reader-python::request::django::uses::calls"
description: "What each method of Django and of its REST framework calls and does in a view that is a class: `get` of a `DetailView` runs `get_object` (D1155)."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::calls`

# module `ikarita-reader-python::request::django::uses::calls`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/calls.rs`](../../../../../../../crates/reader-python/src/request/django/uses/calls.rs)

## What it does

> What each method of Django and of its REST framework calls and does in a
> view that is a class: `get` of a `DetailView` runs `get_object` (D1155).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/calls.rs:4`](../../../../../../../crates/reader-python/src/request/django/uses/calls.rs#L4)

## Used by

- [module `ikarita-reader-python::request::django::uses::holds`](holds.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/holds.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/holds.rs#L7)
- [module `ikarita-reader-python::request::django::uses::views`](views.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/views.rs:11`](../../../../../../../crates/reader-python/src/request/django/uses/views.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__uses__calls["module calls"]:::this
  crate__ikarita_reader_python__request__django__uses__holds["module holds"]
  crate__ikarita_reader_python__request__django__uses__views["module views"]
  crate__ikarita_reader_python__request__django__uses__calls -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses__holds -.-> crate__ikarita_reader_python__request__django__uses__calls
  crate__ikarita_reader_python__request__django__uses__views -.-> crate__ikarita_reader_python__request__django__uses__calls
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
