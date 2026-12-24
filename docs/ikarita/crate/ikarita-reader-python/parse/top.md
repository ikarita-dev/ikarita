---
type: Part
title: "module ikarita-reader-python::parse::top"
description: "Finds the names that a file gives at its top level, and says if an __init__.py only repeats names of other files."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::top`

# module `ikarita-reader-python::parse::top`

- Kind: module
- Code: [`crates/reader-python/src/parse/top.rs`](../../../../../crates/reader-python/src/parse/top.rs)

## What it does

> Finds the names that a file gives at its top level, and says if an __init__.py only repeats names of other files.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::classes`](classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/top.rs:7`](../../../../../crates/reader-python/src/parse/top.rs#L7)
- [module `ikarita-reader-python::parse::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/top.rs:7`](../../../../../crates/reader-python/src/parse/top.rs#L7)
- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/top.rs:5`](../../../../../crates/reader-python/src/parse/top.rs#L5)
- [module `ikarita-reader-python::parse::setup`](setup.md) · approximate · `use` line · [`crates/reader-python/src/parse/top.rs:6`](../../../../../crates/reader-python/src/parse/top.rs#L6)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:10`](../../../../../crates/reader-python/src/parse/walk.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__classes["module classes"]
  crate__ikarita_reader_python__parse__doc["module doc"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__setup["module setup"]
  crate__ikarita_reader_python__parse__top["module top"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__classes
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__doc
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__setup
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__top
  classDef this stroke-width:3px
```
