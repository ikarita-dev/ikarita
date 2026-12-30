---
type: Part
title: "module ikarita-reader-python::request::orm::columns"
description: "Reads the columns and the foreign keys of a table from its class, so that the card of the table shows them."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::orm`](../orm.md) › module `ikarita-reader-python::request::orm::columns`

# module `ikarita-reader-python::request::orm::columns`

- Kind: module
- Code: [`crates/reader-python/src/request/orm/columns.rs`](../../../../../../crates/reader-python/src/request/orm/columns.rs)

## What it does

The description file:

> Reads the columns and the foreign keys of a table from its class, so that the card of the table shows them.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bae3522. The code changed after this text.

The doc comment:

> The columns and the foreign keys of a table that a class makes, as the text
> of `CREATE TABLE`: the schema reads them like the ones of an SQL file.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/columns.rs:4`](../../../../../../crates/reader-python/src/request/orm/columns.rs#L4)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/columns.rs:5`](../../../../../../crates/reader-python/src/request/orm/columns.rs#L5)

## Used by

- [module `ikarita-reader-python::request::orm::relations`](relations.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/orm/relations.rs:6`](../../../../../../crates/reader-python/src/request/orm/relations.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__orm__columns["module columns"]:::this
  crate__ikarita_reader_python__request__orm__relations["module relations"]
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__orm__columns -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__columns -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__orm__columns
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
