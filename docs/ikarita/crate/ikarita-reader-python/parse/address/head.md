---
type: Part
title: "module ikarita-reader-python::parse::address::head"
description: "Finds the fixed start of a text that the code builds from names, templates and defaults."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../../parse.md) › [module `ikarita-reader-python::parse::address`](../address.md) › module `ikarita-reader-python::parse::address::head`

# module `ikarita-reader-python::parse::address::head`

- Kind: module
- Code: [`crates/reader-python/src/parse/address/head.rs`](../../../../../../crates/reader-python/src/parse/address/head.rs)

## What it does

> Finds the fixed start of a text that the code builds from names, templates and defaults.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 3d2115e.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::collect`](../collect.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/address/head.rs:5`](../../../../../../crates/reader-python/src/parse/address/head.rs#L5)
- [module `ikarita-reader-python::parse::names`](../names.md) · approximate · `use` line · [`crates/reader-python/src/parse/address/head.rs:6`](../../../../../../crates/reader-python/src/parse/address/head.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__address__head["module head"]:::this
  crate__ikarita_reader_python__parse__collect["module collect"]:::outside
  crate__ikarita_reader_python__parse__names["module names"]:::outside
  crate__ikarita_reader_python__parse__address__head -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__address__head -.-> crate__ikarita_reader_python__parse__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
