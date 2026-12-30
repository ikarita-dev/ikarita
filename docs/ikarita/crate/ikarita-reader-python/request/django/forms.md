---
type: Part
title: "module ikarita-reader-python::request::django::forms"
description: "Says which model a form or a serializer of Django has, and which of its methods the check of new data runs."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::forms`

# module `ikarita-reader-python::request::django::forms`

- Kind: module
- Code: [`crates/reader-python/src/request/django/forms.rs`](../../../../../../crates/reader-python/src/request/django/forms.rs)

## What it does

The description file:

> Says which model a form or a serializer of Django has, and which of its methods the check of new data runs.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The forms of Django, the serializers of its REST framework and the filters
> of `django_filters`: the model of their `Meta`, their fields, and the
> methods that a check runs.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/forms.rs:5`](../../../../../../crates/reader-python/src/request/django/forms.rs#L5)
- [module `ikarita-reader-python::request::django::classes`](classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/forms.rs:7`](../../../../../../crates/reader-python/src/request/django/forms.rs#L7)
- [module `ikarita-reader-python::request::django::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-python/src/request/django/forms.rs:8`](../../../../../../crates/reader-python/src/request/django/forms.rs#L8)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/forms.rs:6`](../../../../../../crates/reader-python/src/request/django/forms.rs#L6)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]
  crate__ikarita_reader_python__request__django__forms["module forms"]:::this
  crate__ikarita_reader_python__request__django__kinds["module kinds"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__forms -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__forms -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__forms -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__forms -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
