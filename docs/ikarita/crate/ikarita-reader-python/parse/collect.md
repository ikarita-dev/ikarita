---
type: Part
title: "module ikarita-reader-python::parse::collect"
description: "Keeps the calls, the strings and the value of each name of a file, for the addresses and the paths."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::collect`

# module `ikarita-reader-python::parse::collect`

- Kind: module
- Code: [`crates/reader-python/src/parse/collect.rs`](../../../../../crates/reader-python/src/parse/collect.rs)

## What it does

> Keeps the calls, the strings and the value of each name of a file, for the addresses and the paths.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit bb55c5b. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::nodes`](nodes.md) · approximate · `use` line · [`crates/reader-python/src/parse/collect.rs:5`](../../../../../crates/reader-python/src/parse/collect.rs#L5)

## Used by

- [module `ikarita-reader-python::parse::address`](address.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/parse/address.rs:3`](../../../../../crates/reader-python/src/parse/address.rs#L3)
- [module `ikarita-reader-python::parse::reads`](reads.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-python/src/parse/reads.rs:5`](../../../../../crates/reader-python/src/parse/reads.rs#L5)
- [module `ikarita-reader-python::parse::returns`](returns.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/returns.rs:3`](../../../../../crates/reader-python/src/parse/returns.rs#L3)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:6`](../../../../../crates/reader-python/src/parse/walk.rs#L6)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__address["module address"]
  crate__ikarita_reader_python__parse__collect["module collect"]:::this
  crate__ikarita_reader_python__parse__nodes["module nodes"]
  crate__ikarita_reader_python__parse__reads["module reads"]
  crate__ikarita_reader_python__parse__returns["module returns"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__address -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__collect -.-> crate__ikarita_reader_python__parse__nodes
  crate__ikarita_reader_python__parse__reads -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__returns -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__collect
  classDef this stroke-width:3px
```
