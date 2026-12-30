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

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 8 relations of parts inside · [`crates/reader-python/src/request/reach.rs:8`](../../../../../crates/reader-python/src/request/reach.rs#L8)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code, and 6 relations of parts inside · [`crates/reader-python/src/request/reach.rs:10`](../../../../../crates/reader-python/src/request/reach.rs#L10)
- [module `ikarita-reader-python::request::depends`](depends.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/reach/values.rs:7`](../../../../../crates/reader-python/src/request/reach/values.rs#L7)
- [module `ikarita-reader-python::request::django`](django.md) · approximate · `use` line · [`crates/reader-python/src/request/reach.rs:11`](../../../../../crates/reader-python/src/request/reach.rs#L11)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request/reach.rs:12`](../../../../../crates/reader-python/src/request/reach.rs#L12)
- [module `ikarita-reader-python::request::outline`](outline.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/reach.rs:13`](../../../../../crates/reader-python/src/request/reach.rs#L13)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::request::answers`](answers.md) · approximate · `use` line · [`crates/reader-python/src/request/answers.rs:9`](../../../../../crates/reader-python/src/request/answers.rs#L9)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 5 related parts outside and 22 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::reach::found`](reach/found.md) · What all the functions of the requests reach, and the views of Django that are classes (33m): each one has a stop for each method or action. · uses 3, used by 0
- [module `ikarita-reader-python::request::reach::values`](reach/values.md) · The functions that a value runs, and the ones that `Depends(…)` gives (33k). · uses 3, used by 0

### Row 2

- [module `ikarita-reader-python::request::reach::orm`](reach/orm.md) · Joins the tables of SQLAlchemy to the path of a request: the uses of each function, the ones of a method of a base, and the relations that bring more rows. · uses 5, used by 1
- [module `ikarita-reader-python::request::reach::unread`](reach/unread.md) · The queries whose text the code does not say (33k): `conn.execute(text)` with a text that only the running program knows. · uses 4, used by 1

### Row 3

- [module `ikarita-reader-python::request::reach::said`](reach/said.md) · What the code says of the text of a query (33k): the text, nothing, or who says it. · uses 4, used by 1
- [module `ikarita-reader-python::request::reach::tables`](reach/tables.md) · The tables of the SQL text of a function (33k). · uses 3, used by 1
