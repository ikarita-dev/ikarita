---
type: Part
title: "module ikarita-reader-python::parse::refs"
description: "Finds the names of models, modules and classes that Django, SQLAlchemy and Celery take as strings."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::refs`

# module `ikarita-reader-python::parse::refs`

- Kind: module
- Code: [`crates/reader-python/src/parse/refs.rs`](../../../../../crates/reader-python/src/parse/refs.rs)

## What it does

> Finds the names of models, modules and classes that Django, SQLAlchemy and Celery take as strings.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/refs.rs:6`](../../../../../crates/reader-python/src/parse/refs.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::calls`](calls.md) · approximate · path in the code · [`crates/reader-python/src/parse/calls.rs:55`](../../../../../crates/reader-python/src/parse/calls.rs#L55)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/walk.rs:12`](../../../../../crates/reader-python/src/parse/walk.rs#L12)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__calls["module calls"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__refs["module refs"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__refs
  crate__ikarita_reader_python__parse__refs -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__refs
  classDef this stroke-width:3px
```
