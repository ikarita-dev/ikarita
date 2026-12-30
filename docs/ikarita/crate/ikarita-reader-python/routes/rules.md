---
type: Part
title: "module ikarita-reader-python::routes::rules"
description: "Turns the regular expression of an address into a path that a person can read."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::routes`](../routes.md) › module `ikarita-reader-python::routes::rules`

# module `ikarita-reader-python::routes::rules`

- Kind: module
- Code: [`crates/reader-python/src/routes/rules.rs`](../../../../../crates/reader-python/src/routes/rules.rs)

## What it does

The description file:

> Turns the regular expression of an address into a path that a person can read.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit d2137df. The code changed after this text.

The doc comment:

> A regular expression as the path of a route: a person sees no sign of the
> expression (33m).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/routes/rules.rs:4`](../../../../../crates/reader-python/src/routes/rules.rs#L4)

## Used by

- [module `ikarita-reader-python::routes::django`](django.md) · approximate · `use` line · [`crates/reader-python/src/routes/django.rs:8`](../../../../../crates/reader-python/src/routes/django.rs#L8)
- [module `ikarita-reader-python::routes::drf`](drf.md) · approximate · `use` line · [`crates/reader-python/src/routes/drf.rs:8`](../../../../../crates/reader-python/src/routes/drf.rs#L8)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__routes__django["module django"]
  crate__ikarita_reader_python__routes__drf["module drf"]
  crate__ikarita_reader_python__routes__rules["module rules"]:::this
  crate__ikarita_reader_python__routes__django -.-> crate__ikarita_reader_python__routes__rules
  crate__ikarita_reader_python__routes__drf -.-> crate__ikarita_reader_python__routes__rules
  crate__ikarita_reader_python__routes__rules -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
