---
type: Part
title: "module ikarita-reader-python::request::orm::relations"
description: "Reads the relations between two tables, and which ones the library follows by itself when it reads or deletes a row."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::orm`](../orm.md) › module `ikarita-reader-python::request::orm::relations`

# module `ikarita-reader-python::request::orm::relations`

- Kind: module
- Code: [`crates/reader-python/src/request/orm/relations.rs`](../../../../../../crates/reader-python/src/request/orm/relations.rs)

## What it does

The description file:

> Reads the relations between two tables, and which ones the library follows by itself when it reads or deletes a row.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bae3522.

The doc comment:

> The relations of a table (33l): what SQLAlchemy reads and writes by itself,
> because `relationship(…)` says it.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/relations.rs:4`](../../../../../../crates/reader-python/src/request/orm/relations.rs#L4)
- [module `ikarita-reader-python::request::orm::columns`](columns.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/relations.rs:6`](../../../../../../crates/reader-python/src/request/orm/relations.rs#L6)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/relations.rs:5`](../../../../../../crates/reader-python/src/request/orm/relations.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__orm__columns["module columns"]
  crate__ikarita_reader_python__request__orm__relations["module relations"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__orm__columns
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
