---
type: Part
title: "module ikarita-reader-python::request::outline"
description: "The outline of one Python file for the path of a request (33k): its functions and its classes, each with the names that it binds and the expressions that it runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::request`](../request.md) › module `ikarita-reader-python::request::outline`

# module `ikarita-reader-python::request::outline`

- Kind: module
- Code: [`crates/reader-python/src/request/outline.rs`](../../../../../crates/reader-python/src/request/outline.rs)

## What it does

> The outline of one Python file for the path of a request (33k): its
> functions and its classes, each with the names that it binds and the
> expressions that it runs. The parse child makes it from the syntax tree, so
> the reader keeps no tree. Its JSON has short keys and no empty field.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../parse.md) · approximate · 5 relations of parts inside · [`crates/reader-python/src/request/outline/body.rs:11`](../../../../../crates/reader-python/src/request/outline/body.rs#L11)

## Used by

- [module `ikarita-reader-python::parse`](../parse.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/parse/walk.rs:5`](../../../../../crates/reader-python/src/parse/walk.rs#L5)
- [module `ikarita-reader-python::request::answers`](answers.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/answers.rs:8`](../../../../../crates/reader-python/src/request/answers.rs#L8)
- [module `ikarita-reader-python::request::code`](code.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-python/src/request/code.rs:11`](../../../../../crates/reader-python/src/request/code.rs#L11)
- [module `ikarita-reader-python::request::depends`](depends.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/depends.rs:3`](../../../../../crates/reader-python/src/request/depends.rs#L3)
- [module `ikarita-reader-python::request::django`](django.md) · approximate · `use` line, and 23 relations of parts inside · [`crates/reader-python/src/request/django.rs:11`](../../../../../crates/reader-python/src/request/django.rs#L11)
- [module `ikarita-reader-python::request::limits`](limits.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/limits.rs:11`](../../../../../crates/reader-python/src/request/limits.rs#L11)
- [module `ikarita-reader-python::request::names`](names.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/names.rs:11`](../../../../../crates/reader-python/src/request/names.rs#L11)
- [module `ikarita-reader-python::request::orm`](orm.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/orm.rs:8`](../../../../../crates/reader-python/src/request/orm.rs#L8)
- [module `ikarita-reader-python::request::programs`](programs.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/programs.rs:6`](../../../../../crates/reader-python/src/request/programs.rs#L6)
- [module `ikarita-reader-python::request::reach`](reach.md) · approximate · `use` line, path in the code, and 5 relations of parts inside · [`crates/reader-python/src/request/reach.rs:13`](../../../../../crates/reader-python/src/request/reach.rs#L13)
- [module `ikarita-reader-python::request::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/schema.rs:12`](../../../../../crates/reader-python/src/request/schema.rs#L12)
- [module `ikarita-reader-python::request::texts`](texts.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/texts.rs:9`](../../../../../crates/reader-python/src/request/texts.rs#L9)
- [module `ikarita-reader-python::request::ways`](ways.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/request/ways.rs:9`](../../../../../crates/reader-python/src/request/ways.rs#L9)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 6 parts inside, 1 related part outside and 14 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_python__request__outline ["module outline"]
    crate__ikarita_reader_python__request__outline__body["module body"]
    crate__ikarita_reader_python__request__outline__expr["module expr"]
    crate__ikarita_reader_python__request__outline__file["module file"]
    crate__ikarita_reader_python__request__outline__given["module given"]
    crate__ikarita_reader_python__request__outline__guards["module guards"]
    crate__ikarita_reader_python__request__outline__set["module set"]
  end
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__expr
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__given
  crate__ikarita_reader_python__request__outline__body -.-> crate__ikarita_reader_python__request__outline__guards
  crate__ikarita_reader_python__request__outline__expr -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__expr -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__file -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__given -.-> crate__ikarita_reader_python__request__outline__guards
  crate__ikarita_reader_python__request__outline__guards -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__guards -.-> crate__ikarita_reader_python__request__outline__body
  crate__ikarita_reader_python__request__outline__set -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__request__outline__set -.-> crate__ikarita_reader_python__request__outline__body
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::request::outline::file`](outline/file.md) · The outline of a file. · uses 1, used by 0
- [module `ikarita-reader-python::request::outline::set`](outline/set.md) · The names that get a value: an assignment, a `:=` and the names of a `for`. · uses 2, used by 0

### Row 2

- [module `ikarita-reader-python::request::outline::body`](outline/body.md) · The statements of a function: the names that it binds, and what it runs. · uses 4, used by 5

### Row 3

- [module `ikarita-reader-python::request::outline::expr`](outline/expr.md) · One expression of the syntax tree as a small one. · uses 2, used by 1
- [module `ikarita-reader-python::request::outline::given`](outline/given.md) · The values that only some callers give: `timer = kwargs.get("timer", None)`. · uses 3, used by 1
- [module `ikarita-reader-python::request::outline::guards`](outline/guards.md) · The lines that run only for some requests: `if self.action == "list"`, and `if created` in a function that hears a signal (D1159). · uses 2, used by 2
