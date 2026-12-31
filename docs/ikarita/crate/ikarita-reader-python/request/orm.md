---
type: Part
title: "module ikarita-reader-python::request::orm"
description: "Finds the classes of SQLAlchemy and SQLModel that make a table, so that the map shows the tables of an app with an ORM."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::orm`

# module `ikarita-reader-python::request::orm`

- Kind: module
- Code: [`crates/reader-python/src/request/orm.rs`](../../../../../crates/reader-python/src/request/orm.rs)

## What it does

The description file:

> Finds the classes of SQLAlchemy and SQLModel that make a table, so that the map shows the tables of an app with an ORM. It also names the table that an expression of the code means.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bae3522. The code changed after this text.

The doc comment:

> The tables that a class of SQLAlchemy or SQLModel makes (33l), with their
> columns and their relations.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · 2 relations of parts inside · [`crates/reader-python/src/request/orm/uses.rs:5`](../../../../../crates/reader-python/src/request/orm/uses.rs#L5)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/orm.rs:7`](../../../../../crates/reader-python/src/request/orm.rs#L7)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/orm.rs:8`](../../../../../crates/reader-python/src/request/orm.rs#L8)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::django`](django.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/django/models/joins.rs:4`](../../../../../crates/reader-python/src/request/django/models/joins.rs#L4)
- [module `ikarita-reader-python::request::limits`](limits.md) · approximate · `use` line · [`crates/reader-python/src/request/limits.rs:10`](../../../../../crates/reader-python/src/request/limits.rs#L10)
- [module `ikarita-reader-python::request::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/request/names.rs:10`](../../../../../crates/reader-python/src/request/names.rs#L10)
- [module `ikarita-reader-python::request::reach`](reach.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/reach.rs:12`](../../../../../crates/reader-python/src/request/reach.rs#L12)
- [module `ikarita-reader-python::request::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/schema.rs:11`](../../../../../crates/reader-python/src/request/schema.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__django["module django"]
  crate__ikarita_reader_python__request__limits["module limits"]
  crate__ikarita_reader_python__request__names["module names"]
  crate__ikarita_reader_python__request__orm["module orm"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__reach["module reach"]
  crate__ikarita_reader_python__request__schema["module schema"]
  crate__ikarita_reader_python__request__django -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__limits -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__names -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__orm -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__orm -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__schema -.-> crate__ikarita_reader_python__request__orm
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 4 parts inside, 3 related parts outside and 10 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__orm ["module orm"]
    crate__ikarita_reader_python__request__orm__columns["module columns"]
    crate__ikarita_reader_python__request__orm__relations["module relations"]
    crate__ikarita_reader_python__request__orm__rows["module rows"]
    crate__ikarita_reader_python__request__orm__uses["module uses"]
  end
  crate__ikarita_reader_python__request__orm__columns -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__columns -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__orm__columns
  crate__ikarita_reader_python__request__orm__relations -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__orm__rows -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__rows -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__orm__uses -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__orm__uses -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__uses -.-> crate__ikarita_reader_python__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::orm::relations`](orm/relations.md) · Reads the relations between two tables, and which ones the library follows by itself when it reads or deletes a row. · uses 3, used by 0
- [module `ikarita-reader-python::request::orm::rows`](orm/rows.md) · Says the table of a row: of a new object, of a written type, or of the query that gives it. · uses 2, used by 0
- [module `ikarita-reader-python::request::orm::uses`](orm/uses.md) · Finds the tables that a function reads and writes with SQLAlchemy, each with its line, and the queries whose table the code does not say. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-python::request::orm::columns`](orm/columns.md) · Reads the columns and the foreign keys of a table from its class, so that the card of the table shows them. · uses 2, used by 1
