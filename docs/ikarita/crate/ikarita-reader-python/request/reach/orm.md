---
type: Part
title: "module ikarita-reader-python::request::reach::orm"
description: "Joins the tables of SQLAlchemy to the path of a request: the uses of each function, the ones of a method of a base, and the relations that bring more rows."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../../request.md) › [module `ikarita-reader-python::request::reach`](../reach.md) › module `ikarita-reader-python::request::reach::orm`

# module `ikarita-reader-python::request::reach::orm`

- Kind: module
- Code: [`crates/reader-python/src/request/reach/orm.rs`](../../../../../../crates/reader-python/src/request/reach/orm.rs)

## What it does

The description file:

> Joins the tables of SQLAlchemy to the path of a request: the uses of each function, the ones of a method of a base, and the relations that bring more rows.

Written by claude-code/claude-opus-5-6 on 2026-12-30, for commit bae3522.

The doc comment:

> What the functions of a request do with SQLAlchemy (33l): their own uses,
> the ones of a method of a base, and the relations that bring more rows.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/orm.rs:6`](../../../../../../crates/reader-python/src/request/reach/orm.rs#L6)
- [module `ikarita-reader-python::request::code`](../code.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/orm.rs:8`](../../../../../../crates/reader-python/src/request/reach/orm.rs#L8)
- [module `ikarita-reader-python::request::orm`](../orm.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/orm.rs:9`](../../../../../../crates/reader-python/src/request/reach/orm.rs#L9)
- [module `ikarita-reader-python::request::outline`](../outline.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/orm.rs:10`](../../../../../../crates/reader-python/src/request/reach/orm.rs#L10)
- [module `ikarita-reader-python::request::reach::unread`](unread.md) · approximate · `use` line · [`crates/reader-python/src/request/reach/orm.rs:11`](../../../../../../crates/reader-python/src/request/reach/orm.rs#L11)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::reach::found`](found.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/reach/found.rs:8`](../../../../../../crates/reader-python/src/request/reach/found.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__request__code["module code"]:::outside
  crate__ikarita_reader_python__request__orm["module orm"]:::outside
  crate__ikarita_reader_python__request__outline["module outline"]:::outside
  crate__ikarita_reader_python__request__reach__found["module found"]
  crate__ikarita_reader_python__request__reach__orm["module orm"]:::this
  crate__ikarita_reader_python__request__reach__unread["module unread"]
  crate__ikarita_reader_python__request__reach__found -.-> crate__ikarita_reader_python__request__reach__orm
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_model
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__code
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__orm
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__outline
  crate__ikarita_reader_python__request__reach__orm -.-> crate__ikarita_reader_python__request__reach__unread
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
