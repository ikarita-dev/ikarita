---
type: Part
title: "module ikarita-reader-python::apps::signs"
description: "Finds the Apps that no manifest shows: the Django projects, the folders of scripts and the programs beside another language; and the pyproject.toml files that are only data of a crate."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::apps`](../apps.md) › module `ikarita-reader-python::apps::signs`

# module `ikarita-reader-python::apps::signs`

- Kind: module
- Code: [`crates/reader-python/src/apps/signs.rs`](../../../../../crates/reader-python/src/apps/signs.rs)

## What it does

> Finds the Apps that no manifest shows: the Django projects, the folders of scripts and the programs beside another language; and the pyproject.toml files that are only data of a crate.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-python/src/apps/signs.rs:3`](../../../../../crates/reader-python/src/apps/signs.rs#L3)
- [module `ikarita-reader-python::keep`](../keep.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/apps/signs.rs:6`](../../../../../crates/reader-python/src/apps/signs.rs#L6)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/apps/signs.rs:7`](../../../../../crates/reader-python/src/apps/signs.rs#L7)
- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/apps/signs.rs:9`](../../../../../crates/reader-python/src/apps/signs.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_python__apps__signs["module signs"]:::this
  crate__ikarita_reader_python__keep["module keep"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_model
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_reader_python__keep
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__apps__signs -.-> crate__ikarita_reader_python__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
