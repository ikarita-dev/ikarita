---
type: Part
title: "module ikarita-reader-python::parse::doc"
description: "Turns a docstring into a description: it cleans the spaces and drops a title, the sections of arguments and a licence."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::doc`

# module `ikarita-reader-python::parse::doc`

- Kind: module
- Code: [`crates/reader-python/src/parse/doc.rs`](../../../../../crates/reader-python/src/parse/doc.rs)

## What it does

> Turns a docstring into a description: it cleans the spaces and drops a title, the sections of arguments and a licence.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-python::parse::classes`](classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/classes.rs:5`](../../../../../crates/reader-python/src/parse/classes.rs#L5)
- [module `ikarita-reader-python::parse::top`](top.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/top.rs:9`](../../../../../crates/reader-python/src/parse/top.rs#L9)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__classes["module classes"]
  crate__ikarita_reader_python__parse__doc["module doc"]:::this
  crate__ikarita_reader_python__parse__top["module top"]
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__doc
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__doc
  classDef this stroke-width:3px
```
