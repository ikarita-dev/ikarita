---
type: Part
title: "module ikarita-reader-python::request"
description: "The path of a request in a FastAPI app (33k): the steps from each route to the functions and the tables that it can reach."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::request`

# module `ikarita-reader-python::request`

- Kind: module
- Code: [`crates/reader-python/src/request.rs`](../../../../crates/reader-python/src/request.rs)

## What it does

> The path of a request in a FastAPI app (33k): the steps from each route to
> the functions and the tables that it can reach.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 29 relations of parts inside · [`crates/reader-python/src/request.rs:8`](../../../../crates/reader-python/src/request.rs#L8)
- [module `ikarita-reader-python::describe`](describe.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/schema.rs:13`](../../../../crates/reader-python/src/request/schema.rs#L13)
- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line · [`crates/reader-python/src/request.rs:28`](../../../../crates/reader-python/src/request.rs#L28)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-python/src/request.rs:29`](../../../../crates/reader-python/src/request.rs#L29)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · 7 relations of parts inside · [`crates/reader-python/src/request/names.rs:12`](../../../../crates/reader-python/src/request/names.rs#L12)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/programs.rs:8`](../../../../crates/reader-python/src/request/programs.rs#L8)
- [module `ikarita-reader-python::resolve`](resolve.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/request/code.rs:13`](../../../../crates/reader-python/src/request/code.rs#L13)
- [module `ikarita-reader-python::routes`](routes.md) · approximate · `use` line, and 7 relations of parts inside · [`crates/reader-python/src/request.rs:31`](../../../../crates/reader-python/src/request.rs#L31)

Indirect: 5 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line · [`crates/reader-python/src/entries.rs:6`](../../../../crates/reader-python/src/entries.rs#L6)
- [module `ikarita-reader-python::facts`](facts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/facts.rs:16`](../../../../crates/reader-python/src/facts.rs#L16)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/parse.rs:10`](../../../../crates/reader-python/src/parse.rs#L10)

Indirect: 23 more parts, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 13 parts inside, 7 related parts outside and 57 relations.

The picture is too large for this page. Run `ikarita open` to see it in the interactive page.

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::answers`](request/answers.md) · The code that answers each address: a function, or a class with a method or an action. · uses 6, used by 0
- [module `ikarita-reader-python::request::limits`](request/limits.md) · What the path of a request in a Python app leaves out (33k): the words for each App, so that a table that the map cannot name is never silent. · uses 4, used by 0
- [module `ikarita-reader-python::request::names`](request/names.md) · What a file only names (33i, "Python"): the tables of its models, and the names of a library that ask nothing. · uses 6, used by 0
- [module `ikarita-reader-python::request::programs`](request/programs.md) · The programs of the repository that start an app of FastAPI (33k, D1140): a call of uvicorn or of hypercorn, and a command in a Dockerfile, a Compose file, a `Procfile` or a script. · uses 4, used by 0
- [module `ikarita-reader-python::request::texts`](request/texts.md) · The fixed texts of the code (33k): each text that an expression can give, with a hole for each part that only the running program knows. · uses 3, used by 0

### Row 2

- [module `ikarita-reader-python::request::reach`](request/reach.md) · What a request can reach from the function that answers it (33k): the functions, and the tables of the SQL text of each one. · uses 6, used by 1

### Row 3

- [module `ikarita-reader-python::request::django`](request/django.md) · Follows a request through the code of a Django app: which models each function reads and writes, and which methods it runs. · uses 5, used by 4
- [module `ikarita-reader-python::request::schema`](request/schema.md) · The tables that the repository makes, with the place of each one (33d, 36b). · uses 7, used by 1

### Row 4

- [module `ikarita-reader-python::request::code`](request/code.md) · What a name of the code stands for (33k): a function, a class, an object of a class, or something of a library. · uses 5, used by 10
- [module `ikarita-reader-python::request::orm`](request/orm.md) · Finds the classes of SQLAlchemy and SQLModel that make a table, so that the map shows the tables of an app with an ORM. · uses 3, used by 5
- [module `ikarita-reader-python::request::ways`](request/ways.md) · The ways in (33k, D1140): the file that puts an address in an app, and the programs of the repository that start this app. · uses 5, used by 2

### Row 5

- [module `ikarita-reader-python::request::depends`](request/depends.md) · `Depends(get_db)` of FastAPI: code that runs before the one of a route. · uses 1, used by 2
- [module `ikarita-reader-python::request::outline`](request/outline.md) · The outline of one Python file for the path of a request (33k): its functions and its classes, each with the names that it binds and the expressions that it runs. · uses 1, used by 13
