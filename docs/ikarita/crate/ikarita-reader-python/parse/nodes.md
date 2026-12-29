---
type: Part
title: "module ikarita-reader-python::parse::nodes"
description: "The nodes of a tree as one list: a tree is walked one time, and each rule goes over the list, because a walk of tree-sitter costs more than a parse of a small file and its search of a parent starts at the root."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::nodes`

# module `ikarita-reader-python::parse::nodes`

- Kind: module
- Code: [`crates/reader-python/src/parse/nodes.rs`](../../../../../crates/reader-python/src/parse/nodes.rs)

## What it does

> The nodes of a tree as one list: a tree is walked one time, and each rule goes over the list, because a walk of tree-sitter costs more than a parse of a small file and its search of a parent starts at the root.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-python::parse::collect`](collect.md) · approximate · `use` line · [`crates/reader-python/src/parse/collect.rs:5`](../../../../../crates/reader-python/src/parse/collect.rs#L5)
- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/names.rs:5`](../../../../../crates/reader-python/src/parse/names.rs#L5)
- [module `ikarita-reader-python::parse::returns`](returns.md) · approximate · `use` line · [`crates/reader-python/src/parse/returns.rs:4`](../../../../../crates/reader-python/src/parse/returns.rs#L4)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:11`](../../../../../crates/reader-python/src/parse/walk.rs#L11)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__collect["module collect"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__nodes["module nodes"]:::this
  crate__ikarita_reader_python__parse__returns["module returns"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__collect -.-> crate__ikarita_reader_python__parse__nodes
  crate__ikarita_reader_python__parse__names -.-> crate__ikarita_reader_python__parse__nodes
  crate__ikarita_reader_python__parse__returns -.-> crate__ikarita_reader_python__parse__nodes
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__nodes
  classDef this stroke-width:3px
```
