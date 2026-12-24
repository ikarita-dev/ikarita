---
type: Part
title: "module ikarita-reader-python::parse::setup"
description: "Reads the fixed texts of the call in a setup.py."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::setup`

# module `ikarita-reader-python::parse::setup`

- Kind: module
- Code: [`crates/reader-python/src/parse/setup.rs`](../../../../../crates/reader-python/src/parse/setup.rs)

## What it does

> Reads the fixed texts of the call in a setup.py.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-python::parse::calls`](calls.md) · approximate · path in the code · [`crates/reader-python/src/parse/calls.rs:127`](../../../../../crates/reader-python/src/parse/calls.rs#L127)
- [module `ikarita-reader-python::parse::top`](top.md) · approximate · `use` line · [`crates/reader-python/src/parse/top.rs:7`](../../../../../crates/reader-python/src/parse/top.rs#L7)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/walk.rs:12`](../../../../../crates/reader-python/src/parse/walk.rs#L12)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__calls["module calls"]
  crate__ikarita_reader_python__parse__setup["module setup"]:::this
  crate__ikarita_reader_python__parse__top["module top"]
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__calls -.-> crate__ikarita_reader_python__parse__setup
  crate__ikarita_reader_python__parse__top -.-> crate__ikarita_reader_python__parse__setup
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__setup
  classDef this stroke-width:3px
```
