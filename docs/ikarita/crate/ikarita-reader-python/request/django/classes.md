---
type: Part
title: "module ikarita-reader-python::request::django::classes"
description: "Gives the classes above and below each class of a Python app, so that a method is found where Python finds it."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::classes`

# module `ikarita-reader-python::request::django::classes`

- Kind: module
- Code: [`crates/reader-python/src/request/django/classes.rs`](../../../../../../crates/reader-python/src/request/django/classes.rs)

## What it does

The description file:

> Gives the classes above and below each class of a Python app, so that a method is found where Python finds it.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The classes of the code with the ones above them: which one has a method,
> and which class an object of a base can have (33m).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/classes.rs:8`](../../../../../../crates/reader-python/src/request/django/classes.rs#L8)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/classes.rs:9`](../../../../../../crates/reader-python/src/request/django/classes.rs#L9)

## Used by

- [module `ikarita-reader-python::request::django::forms`](forms.md) · approximate · `use` line · [`crates/reader-python/src/request/django/forms.rs:7`](../../../../../../crates/reader-python/src/request/django/forms.rs#L7)
- [module `ikarita-reader-python::request::django::kinds`](kinds.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/django/kinds.rs:10`](../../../../../../crates/reader-python/src/request/django/kinds.rs#L10)
- [module `ikarita-reader-python::request::django::models`](models.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-python/src/request/django/models.rs:9`](../../../../../../crates/reader-python/src/request/django/models.rs#L9)
- [module `ikarita-reader-python::request::django::uses`](uses.md) · approximate · `use` line, and 8 relations of parts inside · [`crates/reader-python/src/request/django/uses.rs:11`](../../../../../../crates/reader-python/src/request/django/uses.rs#L11)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::this
  crate__ikarita_reader_python__request__django__forms["module forms"]
  crate__ikarita_reader_python__request__django__kinds["module kinds"]
  crate__ikarita_reader_python__request__django__models["module models"]
  crate__ikarita_reader_python__request__django__uses["module uses"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__classes -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__classes -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__forms -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__kinds -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses -.-> crate__ikarita_reader_python__request__django__classes
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
