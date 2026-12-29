---
type: Part
title: "module ikarita-reader-python::routes::views"
description: "Finds the code and the methods of a view of Django, also behind decorators and base classes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::routes`](../routes.md) › module `ikarita-reader-python::routes::views`

# module `ikarita-reader-python::routes::views`

- Kind: module
- Code: [`crates/reader-python/src/routes/views.rs`](../../../../../crates/reader-python/src/routes/views.rs)

## What it does

> Finds the code and the methods of a view of Django, also behind decorators and base classes.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit d2137df.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/views.rs:1`](../../../../../crates/reader-python/src/routes/views.rs#L1)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/routes/views.rs:5`](../../../../../crates/reader-python/src/routes/views.rs#L5)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/views.rs:6`](../../../../../crates/reader-python/src/routes/views.rs#L6)
- [module `ikarita-reader-python::routes::answers`](answers.md) · approximate · `use` line · [`crates/reader-python/src/routes/views.rs:3`](../../../../../crates/reader-python/src/routes/views.rs#L3)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::routes::django`](django.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/django.rs:10`](../../../../../crates/reader-python/src/routes/django.rs#L10)
- [module `ikarita-reader-python::routes::drf`](drf.md) · approximate · `use` line · [`crates/reader-python/src/routes/drf.rs:8`](../../../../../crates/reader-python/src/routes/drf.rs#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__routes__answers["module answers"]
  crate__ikarita_reader_python__routes__django["module django"]
  crate__ikarita_reader_python__routes__drf["module drf"]
  crate__ikarita_reader_python__routes__views["module views"]:::this
  crate__ikarita_reader_python__routes__django -.-> crate__ikarita_reader_python__routes__views
  crate__ikarita_reader_python__routes__drf -.-> crate__ikarita_reader_python__routes__views
  crate__ikarita_reader_python__routes__views -.-> crate__ikarita_model
  crate__ikarita_reader_python__routes__views -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__views -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__views -.-> crate__ikarita_reader_python__routes__answers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
