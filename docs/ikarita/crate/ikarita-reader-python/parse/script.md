---
type: Part
title: "module ikarita-reader-python::parse::script"
description: "Reads the packages in the inline metadata of a script."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::parse`](../parse.md) › module `ikarita-reader-python::parse::script`

# module `ikarita-reader-python::parse::script`

- Kind: module
- Code: [`crates/reader-python/src/parse/script.rs`](../../../../../crates/reader-python/src/parse/script.rs)

## What it does

> Reads the packages in the inline metadata of a script.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-python::manifest`](../manifest.md) · approximate · 1 relation of a part inside · [`crates/reader-python/src/manifest/text.rs:2`](../../../../../crates/reader-python/src/manifest/text.rs#L2)
- [module `ikarita-reader-python::parse::walk`](walk.md) · approximate · `use` line, path in the code · [`crates/reader-python/src/parse/walk.rs:15`](../../../../../crates/reader-python/src/parse/walk.rs#L15)

Indirect: 6 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__manifest["module manifest"]:::outside
  crate__ikarita_reader_python__parse__script["module script"]:::this
  crate__ikarita_reader_python__parse__walk["module walk"]
  crate__ikarita_reader_python__manifest -.-> crate__ikarita_reader_python__parse__script
  crate__ikarita_reader_python__parse__walk -.-> crate__ikarita_reader_python__parse__script
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
