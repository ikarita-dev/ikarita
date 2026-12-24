---
type: Part
title: "module ikarita-reader-python::routes::starts"
description: "Finds the files where the routes of a Django app start."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::routes`](../routes.md) › module `ikarita-reader-python::routes::starts`

# module `ikarita-reader-python::routes::starts`

- Kind: module
- Code: [`crates/reader-python/src/routes/starts.rs`](../../../../../crates/reader-python/src/routes/starts.rs)

## What it does

> Finds the files where the routes of a Django app start.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit d2137df.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/routes/starts.rs:3`](../../../../../crates/reader-python/src/routes/starts.rs#L3)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/starts.rs:4`](../../../../../crates/reader-python/src/routes/starts.rs#L4)
- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/routes/starts.rs:5`](../../../../../crates/reader-python/src/routes/starts.rs#L5)
- [module `ikarita-reader-python::resolve`](../resolve.md) · approximate · `use` line · [`crates/reader-python/src/routes/starts.rs:6`](../../../../../crates/reader-python/src/routes/starts.rs#L6)

## Used by

- [module `ikarita-reader-python::routes::django`](django.md) · approximate · `use` line · [`crates/reader-python/src/routes/django.rs:8`](../../../../../crates/reader-python/src/routes/django.rs#L8)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__resolve["module resolve"]:::outside
  crate__ikarita_reader_python__routes__django["module django"]
  crate__ikarita_reader_python__routes__starts["module starts"]:::this
  crate__ikarita_reader_python__routes__django -.-> crate__ikarita_reader_python__routes__starts
  crate__ikarita_reader_python__routes__starts -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__starts -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__starts -.-> crate__ikarita_reader_python__paths
  crate__ikarita_reader_python__routes__starts -.-> crate__ikarita_reader_python__resolve
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
