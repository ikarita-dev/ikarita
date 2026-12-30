---
type: Part
title: "module ikarita-reader-python::request::django::kinds::fields"
description: "Says what a field of a value is in a Django app: a relation of a row, a manager, or a value that a class has."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::kinds`](../kinds.md) › module `ikarita-reader-python::request::django::kinds::fields`

# module `ikarita-reader-python::request::django::kinds::fields`

- Kind: module
- Code: [`crates/reader-python/src/request/django/kinds/fields.rs`](../../../../../../../crates/reader-python/src/request/django/kinds/fields.rs)

## What it does

The description file:

> Says what a field of a value is in a Django app: a relation of a row, a manager, or a value that a class has.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> What a field of a value is: a relation of a row, a manager of a model, or a
> field of an object.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line · [`crates/reader-python/src/request/django/kinds/fields.rs:6`](../../../../../../../crates/reader-python/src/request/django/kinds/fields.rs#L6)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/fields.rs:4`](../../../../../../../crates/reader-python/src/request/django/kinds/fields.rs#L4)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/fields.rs:7`](../../../../../../../crates/reader-python/src/request/django/kinds/fields.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds__fields["module fields"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__kinds__fields -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__fields -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__fields -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
