---
type: Part
title: "module ikarita-reader-python::parse::reads"
description: "Finds the paths that the code of a file reads, for example a CSV file, a prompt or a trained model."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::reads`

# module `ikarita-reader-python::parse::reads`

- Kind: module
- Code: [`crates/reader-python/src/parse/reads.rs`](../../../../../crates/reader-python/src/parse/reads.rs)

## What it does

> Finds the paths that the code of a file reads, for example a CSV file, a prompt or a trained model.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 904fc59. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::address`](address.md) · approximate · `use` line · [`crates/reader-python/src/parse/reads.rs:4`](../../../../../crates/reader-python/src/parse/reads.rs#L4)
- [module `ikarita-reader-python::parse::collect`](collect.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/parse/reads.rs:5`](../../../../../crates/reader-python/src/parse/reads.rs#L5)
- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/parse/reads.rs:6`](../../../../../crates/reader-python/src/parse/reads.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/walk.rs:11`](../../../../../crates/reader-python/src/parse/walk.rs#L11)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__address["module address"]
  crate__ikarita_reader_python__parse__collect["module collect"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__reads["module reads"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__reads -.-> crate__ikarita_reader_python__parse__address
  crate__ikarita_reader_python__parse__reads -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__reads -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__reads
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__collect["module collect"]:::outside
  crate__ikarita_reader_python__parse__names["module names"]:::outside
  subgraph crate__ikarita_reader_python__parse__reads ["module reads"]
    crate__ikarita_reader_python__parse__reads__calls["module calls"]
  end
  crate__ikarita_reader_python__parse__reads__calls -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__reads__calls -.-> crate__ikarita_reader_python__parse__names
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::parse::reads::calls`](reads/calls.md) · Knows which calls read a file or a folder, and which argument is the path. · uses 2, used by 0
