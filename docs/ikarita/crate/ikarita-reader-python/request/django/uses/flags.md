---
type: Part
title: "module ikarita-reader-python::request::django::uses::flags"
description: "A flag that a call turns off: `revision.activate(update_db=False)` does not run the lines of `if update_db` (D1160)."
x-ikarita-format: "1"
---

[Map](../../../../../README.md) › [crate `ikarita-reader-python`](../../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../../request.md) › [module `ikarita-reader-python::request::django`](../../django.md) › [module `ikarita-reader-python::request::django::uses`](../uses.md) › module `ikarita-reader-python::request::django::uses::flags`

# module `ikarita-reader-python::request::django::uses::flags`

- Kind: module
- Code: [`crates/reader-python/src/request/django/uses/flags.rs`](../../../../../../../crates/reader-python/src/request/django/uses/flags.rs)

## What it does

> A flag that a call turns off: `revision.activate(update_db=False)` does not
> run the lines of `if update_db` (D1160). When one call of the code turns a
> flag off, these lines are not of the function: each other call has them.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/flags.rs:10`](../../../../../../../crates/reader-python/src/request/django/uses/flags.rs#L10)
- [module `ikarita-reader-python::request::django::classes`](../classes.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/flags.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/flags.rs#L7)
- [module `ikarita-reader-python::request::django::kinds`](../kinds.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/flags.rs:8`](../../../../../../../crates/reader-python/src/request/django/uses/flags.rs#L8)
- [module `ikarita-reader-python::request::outline`](../../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/uses/flags.rs:11`](../../../../../../../crates/reader-python/src/request/django/uses/flags.rs#L11)

## Used by

- [module `ikarita-reader-python::request::django::uses::gives`](gives.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/gives.rs:9`](../../../../../../../crates/reader-python/src/request/django/uses/gives.rs#L9)
- [module `ikarita-reader-python::request::django::uses::held`](held.md) · approximate · `use` line · [`crates/reader-python/src/request/django/uses/held.rs:7`](../../../../../../../crates/reader-python/src/request/django/uses/held.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__django__kinds["module kinds"]:::outside
  crate__ikarita_reader_python__request__django__uses__flags["module flags"]:::this
  crate__ikarita_reader_python__request__django__uses__gives["module gives"]
  crate__ikarita_reader_python__request__django__uses__held["module held"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__django__uses__flags -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__uses__flags -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__uses__flags -.-> crate__ikarita_reader_python__request__django__kinds
  crate__ikarita_reader_python__request__django__uses__flags -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__uses__gives -.-> crate__ikarita_reader_python__request__django__uses__flags
  crate__ikarita_reader_python__request__django__uses__held -.-> crate__ikarita_reader_python__request__django__uses__flags
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
