---
type: Part
title: "module ikarita-reader-python::commands::groups"
description: "Gives each command of a group its full text, from the program to its own name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::commands`](../commands.md) › module `ikarita-reader-python::commands::groups`

# module `ikarita-reader-python::commands::groups`

- Kind: module
- Code: [`crates/reader-python/src/commands/groups.rs`](../../../../../crates/reader-python/src/commands/groups.rs)

## What it does

> Gives each command of a group its full text, from the program to its own name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit b062ca1.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/commands/groups.rs:3`](../../../../../crates/reader-python/src/commands/groups.rs#L3)
- [module `ikarita-reader-python::commands::graph`](graph.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/commands/groups.rs:5`](../../../../../crates/reader-python/src/commands/groups.rs#L5)
- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/commands/groups.rs:7`](../../../../../crates/reader-python/src/commands/groups.rs#L7)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line · [`crates/reader-python/src/commands/groups.rs:8`](../../../../../crates/reader-python/src/commands/groups.rs#L8)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__commands__graph["module graph"]
  crate__ikarita_reader_python__commands__groups["module groups"]:::this
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_model
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__commands__graph
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
