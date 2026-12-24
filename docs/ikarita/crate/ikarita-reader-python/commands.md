---
type: Part
title: "module ikarita-reader-python::commands"
description: "Finds the commands that a person can type: the scripts of the manifest, the commands of Django and the groups of a library."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::commands`

# module `ikarita-reader-python::commands`

- Kind: module
- Code: [`crates/reader-python/src/commands.rs`](../../../../crates/reader-python/src/commands.rs)

## What it does

> Finds the commands that a person can type: the scripts of the manifest, the commands of Django and the groups of a library.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit b062ca1.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/commands.rs:3`](../../../../crates/reader-python/src/commands.rs#L3)
- [module `ikarita-reader-python::entries`](entries.md) · approximate · `use` line · [`crates/reader-python/src/commands.rs:5`](../../../../crates/reader-python/src/commands.rs#L5)
- [module `ikarita-reader-python::look`](look.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-python/src/commands.rs:6`](../../../../crates/reader-python/src/commands.rs#L6)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-python/src/commands.rs:7`](../../../../crates/reader-python/src/commands.rs#L7)
- [module `ikarita-reader-python::paths`](paths.md) · approximate · `use` line · [`crates/reader-python/src/commands.rs:8`](../../../../crates/reader-python/src/commands.rs#L8)
- [module `ikarita-reader-python::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-python/src/commands.rs:9`](../../../../crates/reader-python/src/commands.rs#L9)
- [module `ikarita-reader-python::routes`](routes.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/commands/graph.rs:5`](../../../../crates/reader-python/src/commands/graph.rs#L5)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-python/src/entry_points.rs:5`](../../../../crates/reader-python/src/entry_points.rs#L5)

Indirect: 1 more part, through the parts above.

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 4 related parts outside and 7 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__look["module look"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__routes["module routes"]:::outside
  subgraph crate__ikarita_reader_python__commands ["module commands"]
    crate__ikarita_reader_python__commands__graph["module graph"]
    crate__ikarita_reader_python__commands__groups["module groups"]
  end
  crate__ikarita_reader_python__commands__graph -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__commands__graph -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__commands__graph -.-> crate__ikarita_reader_python__routes
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_model
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__commands__graph
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__look
  crate__ikarita_reader_python__commands__groups -.-> crate__ikarita_reader_python__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::commands::groups`](commands/groups.md) · Gives each command of a group its full text, from the program to its own name. · uses 4, used by 0

### Row 2

- [module `ikarita-reader-python::commands::graph`](commands/graph.md) · Collects the commands of Click, Typer and Flask, and the group that holds each one. · uses 3, used by 1
