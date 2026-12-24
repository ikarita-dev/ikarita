---
type: Part
title: "module ikarita-reader-python::routes"
description: "Collects the routes of the Python frameworks and the entries of what the code does not say."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::routes`

# module `ikarita-reader-python::routes`

- Kind: module
- Code: [`crates/reader-python/src/routes.rs`](../../../../crates/reader-python/src/routes.rs)

## What it does

> Collects the routes of the Python frameworks and the entries of what the code does not say.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-python/src/routes.rs:3`](../../../../crates/reader-python/src/routes.rs#L3)
- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/routes.rs:5`](../../../../crates/reader-python/src/routes.rs#L5)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-python/src/routes.rs:6`](../../../../crates/reader-python/src/routes.rs#L6)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-python/src/routes.rs:7`](../../../../crates/reader-python/src/routes.rs#L7)

Indirect: 6 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/entry_points.rs:10`](../../../../crates/reader-python/src/entry_points.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__entries["module entries"]
  crate__ikarita_reader_python__entry_Upoints["module entry_points"]
  crate__ikarita_reader_python__look["module look"]
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__routes["module routes"]:::this
  crate__ikarita_reader_python__entry_Upoints -.-> crate__ikarita_reader_python__routes
  crate__ikarita_reader_python__routes -.-> crate__ikarita_model
  crate__ikarita_reader_python__routes -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__routes -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes -.-> crate__ikarita_reader_python__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 2 parts inside, 5 related parts outside and 10 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__entries["module entries"]:::outside
  crate__ikarita_reader_python__entry_Upoints["module entry_points"]:::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_python__routes ["module routes"]
    crate__ikarita_reader_python__routes__answers["module answers"]
    crate__ikarita_reader_python__routes__web["module web"]
  end
  crate__ikarita_reader_python__entry_Upoints -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_model
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_model
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__routes__answers
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::routes::answers`](routes/answers.md) · Finds the methods of one route and the function or the class that answers it. · uses 4, used by 1

### Row 2

- [module `ikarita-reader-python::routes::web`](routes/web.md) · Draws the routes of FastAPI and Flask, with the prefix of each router and blueprint. · uses 5, used by 2
