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

> Turns the regular expression of an address into a path that a person can read.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit d2137df.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-python::routes::django`](django.md) · approximate · `use` line · [`crates/reader-python/src/routes/django.rs:8`](../../../../../crates/reader-python/src/routes/django.rs#L8)
- [module `ikarita-reader-python::routes::drf`](drf.md) · approximate · `use` line · [`crates/reader-python/src/routes/drf.rs:7`](../../../../../crates/reader-python/src/routes/drf.rs#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__routes__django["module django"]
  crate__ikarita_reader_python__routes__drf["module drf"]
  crate__ikarita_reader_python__routes__rules["module rules"]:::this
  crate__ikarita_reader_python__routes__django -.-> crate__ikarita_reader_python__routes__rules
  crate__ikarita_reader_python__routes__drf -.-> crate__ikarita_reader_python__routes__rules
  classDef this stroke-width:3px
```
