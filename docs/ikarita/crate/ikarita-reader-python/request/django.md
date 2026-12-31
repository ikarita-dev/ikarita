---
type: Part
title: "module ikarita-reader-python::request::django"
description: "Follows a request through the code of a Django app: which models each function reads and writes, and which methods it runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::django`

# module `ikarita-reader-python::request::django`

- Kind: module
- Code: [`crates/reader-python/src/request/django.rs`](../../../../../crates/reader-python/src/request/django.rs)

## What it does

The description file:

> Follows a request through the code of a Django app: which models each function reads and writes, and which methods it runs. A method of a base gets the class of its caller.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The path of a request through the code of a Django app (33m): what each
> function does with the models, and the methods that it runs.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, and 9 relations of parts inside · [`crates/reader-python/src/request/django.rs:8`](../../../../../crates/reader-python/src/request/django.rs#L8)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, and 26 relations of parts inside · [`crates/reader-python/src/request/django.rs:10`](../../../../../crates/reader-python/src/request/django.rs#L10)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/django/models/joins.rs:4`](../../../../../crates/reader-python/src/request/django/models/joins.rs#L4)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, and 23 relations of parts inside · [`crates/reader-python/src/request/django.rs:11`](../../../../../crates/reader-python/src/request/django.rs#L11)
- [module `ikarita-reader-python::request::schema`](schema.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/django/models.rs:8`](../../../../../crates/reader-python/src/request/django/models.rs#L8)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::answers`](answers.md) · approximate · `use` line · [`crates/reader-python/src/request/answers.rs:7`](../../../../../crates/reader-python/src/request/answers.rs#L7)
- [module `ikarita-reader-python::request::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/request/names.rs:9`](../../../../../crates/reader-python/src/request/names.rs#L9)
- [module `ikarita-reader-python::request::reach`](reach.md) · approximate · `use` line · [`crates/reader-python/src/request/reach.rs:11`](../../../../../crates/reader-python/src/request/reach.rs#L11)
- [module `ikarita-reader-python::request::schema`](schema.md) · approximate · `use` line · [`crates/reader-python/src/request/schema.rs:10`](../../../../../crates/reader-python/src/request/schema.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__answers["module answers"]
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__django["module django"]:::this
  crate__ikarita_reader_python__request__names["module names"]
  crate__ikarita_reader_python__request__orm["module orm"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__reach["module reach"]
  crate__ikarita_reader_python__request__schema["module schema"]
  crate__ikarita_reader_python__request__answers -.-> crate__ikarita_reader_python__request__django
  crate__ikarita_reader_python__request__django -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__django -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__django -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django -.-> crate__ikarita_reader_python__request__schema
  crate__ikarita_reader_python__request__names -.-> crate__ikarita_reader_python__request__django
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__django
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_reader_python__request__django
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 7 parts inside, 5 related parts outside and 27 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::django::forms`](django/forms.md) · Says which model a form or a serializer of Django has, and which of its methods the check of new data runs. · uses 4, used by 0
- [module `ikarita-reader-python::request::django::gone`](django/gone.md) · Says which other rows go or change when Django removes a row: on_delete, the tables between two models, and generic relations. · uses 3, used by 0
- [module `ikarita-reader-python::request::django::uses`](django/uses.md) · Says what one function reads and writes with the models of Django, and which methods it runs. · uses 6, used by 0

### Row 2

- [module `ikarita-reader-python::request::django::kinds`](django/kinds.md) · Says what a value of the code is for Django: a row, a set of rows, a model, an object or the request. · uses 4, used by 3
- [module `ikarita-reader-python::request::django::signals`](django/signals.md) · Finds the functions that Django runs when a row is saved or removed. · uses 3, used by 1

### Row 3

- [module `ikarita-reader-python::request::django::classes`](django/classes.md) · Gives the classes above and below each class of a Python app, so that a method is found where Python finds it. · uses 2, used by 4
- [module `ikarita-reader-python::request::django::models`](django/models.md) · Finds the models of Django: which class is a table, its name, and what a relation gives. · uses 5, used by 2
