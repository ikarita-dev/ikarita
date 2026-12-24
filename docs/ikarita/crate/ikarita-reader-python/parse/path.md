---
type: Part
title: "module ikarita-reader-python::parse::path"
description: "Reads a path that the code builds from fixed texts, for example BASE_DIR / \"static\"."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::path`

# module `ikarita-reader-python::parse::path`

- Kind: module
- Code: [`crates/reader-python/src/parse/path.rs`](../../../../../crates/reader-python/src/parse/path.rs)

## What it does

> Reads a path that the code builds from fixed texts, for example BASE_DIR / "static".

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::names`](names.md) · approximate · `use` line · [`crates/reader-python/src/parse/path.rs:6`](../../../../../crates/reader-python/src/parse/path.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-python::parse::calls`](calls.md) · approximate · `use` line · [`crates/reader-python/src/parse/calls.rs:3`](../../../../../crates/reader-python/src/parse/calls.rs#L3)
- [module `ikarita-reader-python::parse::settings`](settings.md) · approximate · `use` line · [`crates/reader-python/src/parse/settings.rs:5`](../../../../../crates/reader-python/src/parse/settings.rs#L5)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:10`](../../../../../crates/reader-python/src/parse/walk.rs#L10)

Indirect: 5 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__calls["module calls"]
  crate__ikarita_reader_python__parse__names["module names"]
  crate__ikarita_reader_python__parse__path["module path"]:::this
  crate__ikarita_reader_python__parse__settings["module settings"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__path
  crate__ikarita_reader_python__parse__path -.-> crate__ikarita_reader_python__parse__names
  crate__ikarita_reader_python__parse__settings -.-> crate__ikarita_reader_python__parse__path
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__path
  classDef this stroke-width:3px
```
