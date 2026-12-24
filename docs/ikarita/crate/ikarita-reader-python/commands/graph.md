---
type: Part
title: "module ikarita-reader-python::commands::graph"
description: "Collects the commands of Click, Typer and Flask, and the group that holds each one."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::commands`](../commands.md) › module `ikarita-reader-python::commands::graph`

# module `ikarita-reader-python::commands::graph`

- Kind: module
- Code: [`crates/reader-python/src/commands/graph.rs`](../../../../../crates/reader-python/src/commands/graph.rs)

## What it does

> Collects the commands of Click, Typer and Flask, and the group that holds each one.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit b062ca1.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::look`](../look.md) · approximate · `use` line · [`crates/reader-python/src/commands/graph.rs:3`](../../../../../crates/reader-python/src/commands/graph.rs#L3)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/commands/graph.rs:4`](../../../../../crates/reader-python/src/commands/graph.rs#L4)
- [module `ikarita-reader-python::routes`](../routes.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/commands/graph.rs:5`](../../../../../crates/reader-python/src/commands/graph.rs#L5)

## Used by

- [module `ikarita-reader-python::commands::groups`](groups.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/commands/groups.rs:5`](../../../../../crates/reader-python/src/commands/groups.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__commands__graph["module graph"]:::this
  crate__ikarita_reader_python__commands__groups["module groups"]
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__routes["module routes"]:::outside
  crate__ikarita_reader_python__commands__graph -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__commands__graph -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__commands__graph -.-> crate__ikarita_reader_python__routes
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__commands__graph
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
