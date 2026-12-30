---
type: Part
title: "module ikarita-reader-python::request::django::signals"
description: "Finds the functions that Django runs when a row is saved or removed."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::signals`

# module `ikarita-reader-python::request::django::signals`

- Kind: module
- Code: [`crates/reader-python/src/request/django/signals.rs`](../../../../../../crates/reader-python/src/request/django/signals.rs)

## What it does

The description file:

> Finds the functions that Django runs when a row is saved or removed.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The functions that Django runs when a row is saved or removed: `@receiver`
> and `post_save.connect(…)`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/signals.rs:4`](../../../../../../crates/reader-python/src/request/django/signals.rs#L4)
- [module `ikarita-reader-python::request::django::kinds`](kinds.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/signals.rs:6`](../../../../../../crates/reader-python/src/request/django/signals.rs#L6)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/signals.rs:5`](../../../../../../crates/reader-python/src/request/django/signals.rs#L5)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::django::uses`](uses.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/django/uses.rs:13`](../../../../../../crates/reader-python/src/request/django/uses.rs#L13)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]
  crate__ikarita_reader_python__request__django__signals["module signals"]:::this
  crate__ikarita_reader_python__request__django__uses["module uses"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__signals -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__signals -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__signals -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__uses -.-> crate__ikarita_reader_python__request__django__signals
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
