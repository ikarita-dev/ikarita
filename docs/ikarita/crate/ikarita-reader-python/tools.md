---
type: Part
title: "module ikarita-reader-python::tools"
description: "Finds the tools that an MCP server gives to an assistant."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::tools`

# module `ikarita-reader-python::tools`

- Kind: module
- Code: [`crates/reader-python/src/tools.rs`](../../../../crates/reader-python/src/tools.rs)

## What it does

> Finds the tools that an MCP server gives to an assistant.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit bc13a4e. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/tools.rs:3`](../../../../crates/reader-python/src/tools.rs#L3)
- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line · [`crates/reader-python/src/tools.rs:5`](../../../../crates/reader-python/src/tools.rs#L5)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line · [`crates/reader-python/src/tools.rs:6`](../../../../crates/reader-python/src/tools.rs#L6)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/tools.rs:7`](../../../../crates/reader-python/src/tools.rs#L7)

Indirect: 10 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-python/src/entry_points.rs:12`](../../../../crates/reader-python/src/entry_points.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__entries["module entries"]
  crate__ikarita_reader_python__entry_Upoints["module entry_points"]
  crate__ikarita_reader_python__look["module look"]
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__tools["module tools"]:::this
  crate__ikarita_reader_python__entry_Upoints -.-> crate__ikarita_reader_python__tools
  crate__ikarita_reader_python__tools -.-> crate__ikarita_model
  crate__ikarita_reader_python__tools -.-> crate__ikarita_reader_python__entries
  crate__ikarita_reader_python__tools -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__tools -.-> crate__ikarita_reader_python__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
