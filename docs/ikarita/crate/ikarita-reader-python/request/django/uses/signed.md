---
type: Part
title: "module ikarita-reader-python::request::django::uses::signed"
description: "The decorators of a view that ask who the user is: `@login_required`."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::signed`

# module `ikarita-reader-python::request::django::uses::signed`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/signed.rs`](../../../../../../../crates/reader-python/src/request/django/uses/signed.rs)

## What it does

> The decorators of a view that ask who the user is: `@login_required`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/signed.rs:3`](../../../../../../../crates/reader-python/src/request/django/uses/signed.rs#L3)
- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/signed.rs:6`](../../../../../../../crates/reader-python/src/request/django/uses/signed.rs#L6)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/signed.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/signed.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__uses__signed["module signed"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__signed -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django__uses__signed -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__signed -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
