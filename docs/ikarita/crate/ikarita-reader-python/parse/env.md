---
type: Part
title: "module ikarita-reader-python::parse::env"
description: "Finds the environment variables that a file reads, by name."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::env`

# module `ikarita-reader-python::parse::env`

- Kind: module
- Code: [`crates/reader-python/src/parse/env.rs`](../../../../../crates/reader-python/src/parse/env.rs)

## What it does

> Finds the environment variables that a file reads, by name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/env.rs:4`](../../../../../crates/reader-python/src/parse/env.rs#L4)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::classes`](classes.md) · approximate · `use` line · [`crates/reader-python/src/parse/classes.rs:6`](../../../../../crates/reader-python/src/parse/classes.rs#L6)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:15`](../../../../../crates/reader-python/src/parse/walk.rs#L15)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__classes["module classes"]
  crate__ikarita_reader_python__parse__env["module env"]:::this
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__env
  crate__ikarita_reader_python__parse__env -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__env
  classDef this stroke-width:3px
```
