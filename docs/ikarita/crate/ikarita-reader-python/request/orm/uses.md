---
type: Part
title: "module ikarita-reader-python::request::orm::uses"
description: "Finds the tables that a function reads and writes with SQLAlchemy, each with its line, and the queries whose table the code does not say."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::orm`](../orm.md) › module `ikarita-reader-python::request::orm::uses`

# module `ikarita-reader-python::request::orm::uses`

- Kind: module
- Code: [`crates/reader-python/src/request/orm/uses.rs`](../../../../../../crates/reader-python/src/request/orm/uses.rs)

## What it does

The description file:

> Finds the tables that a function reads and writes with SQLAlchemy, each with its line, and the queries whose table the code does not say.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bae3522.

The doc comment:

> What a function reads and writes with SQLAlchemy (33l).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/orm/uses.rs:5`](../../../../../../crates/reader-python/src/request/orm/uses.rs#L5)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/orm/uses.rs:7`](../../../../../../crates/reader-python/src/request/orm/uses.rs#L7)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/request/orm/uses.rs:8`](../../../../../../crates/reader-python/src/request/orm/uses.rs#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__orm__uses["module uses"]:::this
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__orm__uses -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__orm__uses -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__uses -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 3 related parts outside and 3 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__orm__uses ["module uses"]
    crate__ikarita_reader_python__request__orm__uses__calls["module calls"]
  end
  crate__ikarita_reader_python__request__orm__uses__calls -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__orm__uses__calls -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__orm__uses__calls -.-> crate__ikarita_reader_python__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::orm::uses::calls`](uses/calls.md) · Reads the calls of a function for its uses of the tables: a query, a method of a session, and a method of a class or of a row. · uses 3, used by 0
