---
type: Part
title: "module ikarita-reader-python::parse::databases"
description: "Finds the word for a database engine in the settings of Django, in an address and in a type."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::databases`

# module `ikarita-reader-python::parse::databases`

- Kind: module
- Code: [`crates/reader-python/src/parse/databases.rs`](../../../../../crates/reader-python/src/parse/databases.rs)

## What it does

> Finds the word for a database engine in the settings of Django, in an address and in a type. No other text of an address leaves it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/databases.rs:6`](../../../../../crates/reader-python/src/parse/databases.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::calls`](calls.md) · approximate · path in the code · [`crates/reader-python/src/parse/calls.rs:52`](../../../../../crates/reader-python/src/parse/calls.rs#L52)
- [module `ikarita-reader-python::parse::classes`](classes.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/classes.rs:4`](../../../../../crates/reader-python/src/parse/classes.rs#L4)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:15`](../../../../../crates/reader-python/src/parse/walk.rs#L15)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__calls["module calls"]
  crate__ikarita_reader_python__parse__classes["module classes"]
  crate__ikarita_reader_python__parse__databases["module databases"]:::this
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__databases
  crate__ikarita_reader_python__parse__classes -.-> crate__ikarita_reader_python__parse__databases
  crate__ikarita_reader_python__parse__databases -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__databases
  classDef this stroke-width:3px
```
