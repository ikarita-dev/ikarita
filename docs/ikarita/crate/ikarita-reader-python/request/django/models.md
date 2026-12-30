---
type: Part
title: "module ikarita-reader-python::request::django::models"
description: "Finds the models of Django: which class is a table, its name, and what a relation gives."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::django`](../django.md) › module `ikarita-reader-python::request::django::models`

# module `ikarita-reader-python::request::django::models`

- Kind: module
- Code: [`crates/reader-python/src/request/django/models.rs`](../../../../../../crates/reader-python/src/request/django/models.rs)

## What it does

The description file:

> Finds the models of Django: which class is a table, its name, and what a relation gives.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bb9bb7a. The code changed after this text.

The doc comment:

> The models of Django (33m, D1154): which class is a table, its name, and
> the relations between them.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-python/src/request/django/models.rs:6`](../../../../../../crates/reader-python/src/request/django/models.rs#L6)
- [module `ikarita-reader-python::request::django::classes`](classes.md) · approximate · `use` line, and 3 relations of parts inside · [`crates/reader-python/src/request/django/models.rs:9`](../../../../../../crates/reader-python/src/request/django/models.rs#L9)
- [module `ikarita-reader-python::request::orm`](../orm.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/django/models/joins.rs:4`](../../../../../../crates/reader-python/src/request/django/models/joins.rs#L4)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-python/src/request/django/models.rs:7`](../../../../../../crates/reader-python/src/request/django/models.rs#L7)
- [module `ikarita-reader-python::request::schema`](../schema.md) · approximate · `use` line · [`crates/reader-python/src/request/django/models.rs:8`](../../../../../../crates/reader-python/src/request/django/models.rs#L8)

## Used by

- [module `ikarita-reader-python::request::django::gone`](gone.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/django/gone.rs:10`](../../../../../../crates/reader-python/src/request/django/gone.rs#L10)
- [module `ikarita-reader-python::request::django::kinds`](kinds.md) · approximate · `use` line · [`crates/reader-python/src/request/django/kinds.rs:11`](../../../../../../crates/reader-python/src/request/django/kinds.rs#L11)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]
  crate__ikarita_reader_python__request__django__gone["module gone"]
  crate__ikarita_reader_python__request__django__kinds["module kinds"]
  crate__ikarita_reader_python__request__django__models["module models"]:::this
  crate__ikarita_reader_python__request__orm["module orm"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__schema["module schema"]:::outside
  crate__ikarita_reader_python__request__django__gone -.-> crate__ikarita_reader_python__request__django__models
  crate__ikarita_reader_python__request__django__kinds -.-> crate__ikarita_reader_python__request__django__models
  crate__ikarita_reader_python__request__django__models -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__models -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__django__models -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__models -.-> crate__ikarita_reader_python__request__schema
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 3 parts inside, 4 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__django__classes["module classes"]:::outside
  crate__ikarita_reader_python__request__orm["module orm"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__django__models ["module models"]
    crate__ikarita_reader_python__request__django__models__bases["module bases"]
    crate__ikarita_reader_python__request__django__models__joins["module joins"]
    crate__ikarita_reader_python__request__django__models__names["module names"]
  end
  crate__ikarita_reader_python__request__django__models__bases -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__models__bases -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__django__models__joins -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__django__models__names -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__django__models__names -.-> crate__ikarita_reader_python__request__django__classes
  crate__ikarita_reader_python__request__django__models__names -.-> crate__ikarita_reader_python__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::django::models::bases`](models/bases.md) · The classes of the packages that make a class of an app a model (D1154). · uses 2, used by 0
- [module `ikarita-reader-python::request::django::models::joins`](models/joins.md) · Reads the fields of a Django model: columns, relations with their other side, managers, and the table as SQL. · uses 4, used by 0
- [module `ikarita-reader-python::request::django::models::names`](models/names.md) · Gives the name of the app of a Django model, and finds the model that a text or a name of the code says. · uses 3, used by 0
