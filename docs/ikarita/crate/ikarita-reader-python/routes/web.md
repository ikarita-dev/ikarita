---
type: Part
title: "module ikarita-reader-python::routes::web"
description: "Draws the routes of FastAPI and Flask, with the prefix of each router and blueprint."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::routes`](../routes.md) › module `ikarita-reader-python::routes::web`

# module `ikarita-reader-python::routes::web`

- Kind: module
- Code: [`crates/reader-python/src/routes/web.rs`](../../../../../crates/reader-python/src/routes/web.rs)

## What it does

> Draws the routes of FastAPI and Flask, with the prefix of each router and blueprint.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/web.rs:3`](../../../../../crates/reader-python/src/routes/web.rs#L3)
- [module `ikarita-reader-python::entries`](../entries.md) · approximate · `use` line · [`crates/reader-python/src/routes/web.rs:7`](../../../../../crates/reader-python/src/routes/web.rs#L7)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/routes/web.rs:8`](../../../../../crates/reader-python/src/routes/web.rs#L8)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/web.rs:9`](../../../../../crates/reader-python/src/routes/web.rs#L9)
- [module `ikarita-reader-python::routes::answers`](answers.md) · approximate · `use` line · [`crates/reader-python/src/routes/web.rs:5`](../../../../../crates/reader-python/src/routes/web.rs#L5)

## Used by

- [module `ikarita-reader-python::commands`](../commands.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/commands/graph.rs:5`](../../../../../crates/reader-python/src/commands/graph.rs#L5)
- [module `ikarita-reader-python::entry_points`](../entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/entry_points.rs:11`](../../../../../crates/reader-python/src/entry_points.rs#L11)
- [module `ikarita-reader-python::pages`](../pages.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/pages.rs:11`](../../../../../crates/reader-python/src/pages.rs#L11)
- [module `ikarita-reader-python::request`](../request.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/request.rs:27`](../../../../../crates/reader-python/src/request.rs#L27)
- [module `ikarita-reader-python::routes::answers`](answers.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/routes/answers.rs:3`](../../../../../crates/reader-python/src/routes/answers.rs#L3)

Indirect: 3 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__commands["module commands"]:::outside
  crate__ikarita_reader_python__entries["module entries"]:::outside
  crate__ikarita_reader_python__entry_Upoints["module entry_points"]:::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__pages["module pages"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__request["module request"]:::outside
  crate__ikarita_reader_python__routes__answers["module answers"]
  crate__ikarita_reader_python__routes__web["module web"]:::this
  crate__ikarita_reader_python__commands -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__entry_Upoints -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__pages -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__request -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__routes__answers -.-> crate__ikarita_reader_python__routes__web
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_model
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__routes__web -.-> crate__ikarita_reader_python__routes__answers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
