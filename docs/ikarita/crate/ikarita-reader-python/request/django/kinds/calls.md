---
type: Part
title: "module ikarita-reader-python::request::django::kinds::calls"
description: "Says what a call gives in a Django app, and which function of the repository it runs."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::kinds`](../kinds.md) › module `ikarita-reader-python::request::django::kinds::calls`

# module `ikarita-reader-python::request::django::kinds::calls`

- Kind: module
- Code: [`crates/reader-python/src/request/django/kinds/calls.rs`](../../../../../../../crates/reader-python/src/request/django/kinds/calls.rs)

## What it does

The description file:

> Says what a call gives in a Django app, and which function of the repository it runs.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> What a call gives, and the function that it runs.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/calls.rs:5`](../../../../../../../crates/reader-python/src/request/django/kinds/calls.rs#L5)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/calls.rs:3`](../../../../../../../crates/reader-python/src/request/django/kinds/calls.rs#L3)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/kinds/calls.rs:6`](../../../../../../../crates/reader-python/src/request/django/kinds/calls.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds__calls["module calls"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__kinds__calls -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__kinds__calls -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds__calls -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
