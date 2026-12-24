---
type: Part
title: "module ikarita-reader-python::look"
description: "Follows a name of the code to its value, its object, its function or its class, also in another file."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::look`

# module `ikarita-reader-python::look`

- Kind: module
- Code: [`crates/reader-python/src/look.rs`](../../../../crates/reader-python/src/look.rs)

## What it does

> Follows a name of the code to its value, its object, its function or its class, also in another file.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 745d826. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/look.rs:1`](../../../../crates/reader-python/src/look.rs#L1)
- [module `ikarita-reader-python::apps`](apps.md) · approximate · `use` line · [`crates/reader-python/src/look.rs:3`](../../../../crates/reader-python/src/look.rs#L3)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/look.rs:4`](../../../../crates/reader-python/src/look.rs#L4)
- [module `ikarita-reader-python::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-python/src/look.rs:5`](../../../../crates/reader-python/src/look.rs#L5)
- [module `ikarita-reader-python::run`](run.md) · approximate · `use` line · [`crates/reader-python/src/look.rs:6`](../../../../crates/reader-python/src/look.rs#L6)

Indirect: 3 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::commands`](commands.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-python/src/commands.rs:6`](../../../../crates/reader-python/src/commands.rs#L6)
- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-python/src/entry_points.rs:7`](../../../../crates/reader-python/src/entry_points.rs#L7)
- [module `ikarita-reader-python::pages`](pages.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/pages.rs:6`](../../../../crates/reader-python/src/pages.rs#L6)
- [module `ikarita-reader-python::routes`](routes.md) · approximate · `use` line, and 6 relations of parts inside · [`crates/reader-python/src/routes.rs:6`](../../../../crates/reader-python/src/routes.rs#L6)
- [module `ikarita-reader-python::tools`](tools.md) · approximate · `use` line · [`crates/reader-python/src/tools.rs:6`](../../../../crates/reader-python/src/tools.rs#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__apps["module apps"]
  crate__ikarita_reader_python__commands["module commands"]
  crate__ikarita_reader_python__entry_Upoints["module entry_points"]
  crate__ikarita_reader_python__look["module look"]:::this
  crate__ikarita_reader_python__pages["module pages"]
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__resolve["module resolve"]
  crate__ikarita_reader_python__routes["module routes"]
  crate__ikarita_reader_python__run["module run"]
  crate__ikarita_reader_python__tools["module tools"]
  crate__ikarita_reader_python__commands -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__entry_Upoints -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__look -.-> crate__ikarita_model
  crate__ikarita_reader_python__look -.-> crate__ikarita_reader_python__apps
  crate__ikarita_reader_python__look -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__look -.-> crate__ikarita_reader_python__resolve
  crate__ikarita_reader_python__look -.-> crate__ikarita_reader_python__run
  crate__ikarita_reader_python__pages -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__routes -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__tools -.-> crate__ikarita_reader_python__look
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
