---
type: Part
title: "module ikarita-reader-python::notebook"
description: "Reads a notebook: its title and the code of its cells, never an output."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-python`](../ikarita-reader-python.md) › module `ikarita-reader-python::notebook`

# module `ikarita-reader-python::notebook`

- Kind: module
- Code: [`crates/reader-python/src/notebook.rs`](../../../../crates/reader-python/src/notebook.rs)

## What it does

> Reads a notebook: its title and the code of its cells, never an output.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 60c62aa.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/notebook.rs:1`](../../../../crates/reader-python/src/notebook.rs#L1)
- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line · [`crates/reader-python/src/notebook.rs:5`](../../../../crates/reader-python/src/notebook.rs#L5)

Indirect: 11 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse.rs:8`](../../../../crates/reader-python/src/parse.rs#L8)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__notebook["module notebook"]:::this
  crate__ikarita_reader_python__parse["module parse"]
  crate__ikarita_reader_python__notebook -.-> crate__ikarita_model
  crate__ikarita_reader_python__notebook -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__parse -.-> crate__ikarita_reader_python__notebook
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_python__notebook ["module notebook"]
    crate__ikarita_reader_python__notebook__json["module json"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::notebook::json`](notebook/json.md) · Goes over the JSON text of a notebook one time and keeps only what the reader asks for. · uses 0, used by 0
