---
type: Part
title: "module ikarita-reader-python::parse::classes"
description: "Reads the classes of a file, and the variables and the engine that the fields of a settings class of pydantic name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::classes`

# module `ikarita-reader-python::parse::classes`

- Kind: module
- Code: [`crates/reader-python/src/parse/classes.rs`](../../../../../crates/reader-python/src/parse/classes.rs)

## What it does

> Reads the classes of a file, and the variables and the engine that the fields of a settings class of pydantic name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::databases`](databases.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/classes.rs:4`](../../../../../crates/reader-python/src/parse/classes.rs#L4)
- [module `ikarita-reader-python::parse::doc`](doc.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/classes.rs:5`](../../../../../crates/reader-python/src/parse/classes.rs#L5)
- [module `ikarita-reader-python::parse::env`](env.md) · approximate · `use` line · [`crates/reader-python/src/parse/classes.rs:6`](../../../../../crates/reader-python/src/parse/classes.rs#L6)
- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/classes.rs:7`](../../../../../crates/reader-python/src/parse/classes.rs#L7)

## Used by

- [module `ikarita-reader-python::parse::top`](top.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/top.rs:7`](../../../../../crates/reader-python/src/parse/top.rs#L7)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:11`](../../../../../crates/reader-python/src/parse/walk.rs#L11)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__classes["module classes"]:::this
  crate__ikarita_reader_python__parse__databases["module databases"]
  crate__ikarita_reader_python__parse__doc["module doc"]
  crate__ikarita_reader_python__parse__env["module env"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__top["module top"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__databases
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__doc
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__env
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__classes
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__classes
  classDef this stroke-width:3px
```
