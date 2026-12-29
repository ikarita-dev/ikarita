---
type: Part
title: "module ikarita-reader-python::request::reach"
description: "What a request can reach from the function that answers it (33k): the functions, and the tables of the SQL text of each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::reach`

# module `ikarita-reader-python::request::reach`

- Kind: module
- Code: [`crates/reader-python/src/request/reach.rs`](../../../../../crates/reader-python/src/request/reach.rs)

## What it does

> What a request can reach from the function that answers it (33k): the
> functions, and the tables of the SQL text of each one.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 7 relations of parts inside · [`crates/reader-python/src/request/reach.rs:8`](../../../../../crates/reader-python/src/request/reach.rs#L8)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/reach.rs:10`](../../../../../crates/reader-python/src/request/reach.rs#L10)
- [module `ikarita-reader-python::request::depends`](depends.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/reach/values.rs:7`](../../../../../crates/reader-python/src/request/reach/values.rs#L7)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/reach.rs:11`](../../../../../crates/reader-python/src/request/reach.rs#L11)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/reach.rs:12`](../../../../../crates/reader-python/src/request/reach.rs#L12)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]
  crate__ikarita_reader_python__request__depends["module depends"]
  crate__ikarita_reader_python__request__orm["module orm"]
  crate__ikarita_reader_python__request__outline["module outline"]
  crate__ikarita_reader_python__request__reach["module reach"]:::this
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__depends
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__reach -.-> crate__ikarita_reader_python__request__outline
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 5 parts inside, 5 related parts outside and 19 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__depends["module depends"]:::outside
  crate__ikarita_reader_python__request__orm["module orm"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  subgraph crate__ikarita_reader_python__request__reach ["module reach"]
    crate__ikarita_reader_python__request__reach__orm["module orm"]
    crate__ikarita_reader_python__request__reach__said["module said"]
    crate__ikarita_reader_python__request__reach__tables["module tables"]
    crate__ikarita_reader_python__request__reach__unread["module unread"]
    crate__ikarita_reader_python__request__reach__values["module values"]
  end
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__reach__unread
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__said -.-> crate__ikarita_reader_python__request__reach__tables
  crate__ikarita_reader_python__request__reach__tables -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__tables -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__tables -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__unread -.-> crate__ikarita_reader_python__request__reach__said
  crate__ikarita_reader_python__request__reach__values -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__values -.-> crate__ikarita_reader_python__request__depends
  crate__ikarita_reader_python__request__reach__values -.-> crate__ikarita_reader_python__request__outline
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::reach::orm`](reach/orm.md) · Joins the tables of SQLAlchemy to the path of a request: the uses of each function, the ones of a method of a base, and the relations that bring more rows. · uses 5, used by 0
- [module `ikarita-reader-python::request::reach::values`](reach/values.md) · The functions that a value runs, and the ones that `Depends(…)` gives (33k). · uses 3, used by 0

### Row 2

- [module `ikarita-reader-python::request::reach::unread`](reach/unread.md) · The queries whose text the code does not say (33k): `conn.execute(text)` with a text that only the running program knows. · uses 4, used by 1

### Row 3

- [module `ikarita-reader-python::request::reach::said`](reach/said.md) · What the code says of the text of a query (33k): the text, nothing, or who says it. · uses 4, used by 1
- [module `ikarita-reader-python::request::reach::tables`](reach/tables.md) · The tables of the SQL text of a function (33k). · uses 3, used by 1
