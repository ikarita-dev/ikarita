---
type: Part
title: "module ikarita-reader-python::routes::answers"
description: "Finds the methods of one route and the function or the class that answers it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::routes`](../routes.md) › module `ikarita-reader-python::routes::answers`

# module `ikarita-reader-python::routes::answers`

- Kind: module
- Code: [`crates/reader-python/src/routes/answers.rs`](../../../../../crates/reader-python/src/routes/answers.rs)

## What it does

> Finds the methods of one route and the function or the class that answers it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 67dad6f.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/answers.rs:1`](../../../../../crates/reader-python/src/routes/answers.rs#L1)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/routes/answers.rs:5`](../../../../../crates/reader-python/src/routes/answers.rs#L5)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/answers.rs:6`](../../../../../crates/reader-python/src/routes/answers.rs#L6)
- [module `ikarita-reader-python::routes::web`](web.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/answers.rs:3`](../../../../../crates/reader-python/src/routes/answers.rs#L3)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::routes::views`](views.md) · approximate · `use` line · [`crates/reader-python/src/routes/views.rs:3`](../../../../../crates/reader-python/src/routes/views.rs#L3)
- [module `ikarita-reader-python::routes::web`](web.md) · approximate · `use` line · [`crates/reader-python/src/routes/web.rs:6`](../../../../../crates/reader-python/src/routes/web.rs#L6)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__routes__answers["module answers"]:::this
  crate__ikarita_reader_python__routes__views["module views"]
  crate__ikarita_reader_python__routes__web["module web"]
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_model
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__routes__views -.-> crate__ikarita_reader_python__routes__answers
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__routes__answers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
