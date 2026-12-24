---
type: Part
title: "module ikarita-reader-python::manifest::text"
description: "Reads requirements.txt, with the files that it names, and setup.cfg."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::manifest`](../manifest.md) › module `ikarita-reader-python::manifest::text`

# module `ikarita-reader-python::manifest::text`

- Kind: module
- Code: [`crates/reader-python/src/manifest/text.rs`](../../../../../crates/reader-python/src/manifest/text.rs)

## What it does

> Reads requirements.txt, with the files that it names, and setup.cfg.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::parse`](../parse.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/manifest/text.rs:2`](../../../../../crates/reader-python/src/manifest/text.rs#L2)
- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/manifest/text.rs:3`](../../../../../crates/reader-python/src/manifest/text.rs#L3)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__manifest__text["module text"]:::this
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__manifest__text -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__manifest__text -.-> crate__ikarita_reader_python__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
