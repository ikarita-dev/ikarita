---
type: Part
title: "module ikarita-reader-python::parse::address"
description: "Finds the addresses of other services in the code of a file, and which of them a request reaches."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::address`

# module `ikarita-reader-python::parse::address`

- Kind: module
- Code: [`crates/reader-python/src/parse/address.rs`](../../../../../crates/reader-python/src/parse/address.rs)

## What it does

> Finds the addresses of other services in the code of a file, and which of them a request reaches.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit bb55c5b. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/address.rs:6`](../../../../../crates/reader-python/src/parse/address.rs#L6)
- [module `ikarita-reader-python::parse::collect`](collect.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/parse/address.rs:3`](../../../../../crates/reader-python/src/parse/address.rs#L3)
- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-python/src/parse/address.rs:4`](../../../../../crates/reader-python/src/parse/address.rs#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::reads`](reads.md) · approximate · `use` line · [`crates/reader-python/src/parse/reads.rs:4`](../../../../../crates/reader-python/src/parse/reads.rs#L4)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/walk.rs:5`](../../../../../crates/reader-python/src/parse/walk.rs#L5)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__parse__address["module address"]:::this
  crate__ikarita_reader_python__parse__collect["module collect"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__reads["module reads"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__address -.-> crate__ikarita_model
  crate__ikarita_reader_python__parse__address -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__address -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__reads -.-> crate__ikarita_reader_python__parse__address
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__address
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__collect["module collect"]:::outside
  crate__ikarita_reader_python__parse__names["module names"]:::outside
  subgraph crate__ikarita_reader_python__parse__address ["module address"]
    crate__ikarita_reader_python__parse__address__head["module head"]
  end
  crate__ikarita_reader_python__parse__address__head -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__address__head -.-> crate__ikarita_reader_python__parse__names
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-python::parse::address::head`](address/head.md) · Finds the fixed start of a text that the code builds from names, templates and defaults. · uses 2, used by 0
