---
type: Part
title: "module ikarita-reader-python::parse::errors"
description: "Finds the errors of a parsed file and the part that still counts, and knows the two gaps of the grammar."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::errors`

# module `ikarita-reader-python::parse::errors`

- Kind: module
- Code: [`crates/reader-python/src/parse/errors.rs`](../../../../../crates/reader-python/src/parse/errors.rs)

## What it does

> Finds the errors of a parsed file and the part that still counts, and knows the two gaps of the grammar.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line · [`crates/reader-python/src/parse/walk.rs:5`](../../../../../crates/reader-python/src/parse/walk.rs#L5)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__errors["module errors"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__errors
  classDef this stroke-width:3px
```
