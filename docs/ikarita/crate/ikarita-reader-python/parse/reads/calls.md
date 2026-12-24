---
type: Part
title: "module ikarita-reader-python::parse::reads::calls"
description: "Knows which calls read a file or a folder, and which argument is the path."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-python`](../../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../../parse.md) › [module `ikarita-reader-python::parse::reads`](../reads.md) › module `ikarita-reader-python::parse::reads::calls`

# module `ikarita-reader-python::parse::reads::calls`

- Kind: module
- Code: [`crates/reader-python/src/parse/reads/calls.rs`](../../../../../../crates/reader-python/src/parse/reads/calls.rs)

## What it does

> Knows which calls read a file or a folder, and which argument is the path.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 3d2115e. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse::collect`](../collect.md) · approximate · `use` line · [`crates/reader-python/src/parse/reads/calls.rs:3`](../../../../../../crates/reader-python/src/parse/reads/calls.rs#L3)
- [module `ikarita-reader-python::parse::names`](../names.md) · approximate · `use` line · [`crates/reader-python/src/parse/reads/calls.rs:4`](../../../../../../crates/reader-python/src/parse/reads/calls.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__parse__collect["module collect"]:::outside
  crate__ikarita_reader_python__parse__names["module names"]:::outside
  crate__ikarita_reader_python__parse__reads__calls["module calls"]:::this
  crate__ikarita_reader_python__parse__reads__calls -.-> crate__ikarita_reader_python__parse__collect
  crate__ikarita_reader_python__parse__reads__calls -.-> crate__ikarita_reader_python__parse__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
