---
type: Part
title: "module ikarita-reader-python::resolve::modules"
description: "Finds the file of a module name in the folders where Python looks for it."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::resolve`](../resolve.md) › module `ikarita-reader-python::resolve::modules`

# module `ikarita-reader-python::resolve::modules`

- Kind: module
- Code: [`crates/reader-python/src/resolve/modules.rs`](../../../../../crates/reader-python/src/resolve/modules.rs)

## What it does

> Finds the file of a module name in the folders where Python looks for it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::apps`](../apps.md) · approximate · `use` line · [`crates/reader-python/src/resolve/modules.rs:3`](../../../../../crates/reader-python/src/resolve/modules.rs#L3)
- [module `ikarita-reader-python::manifest`](../manifest.md) · approximate · `use` line · [`crates/reader-python/src/resolve/modules.rs:4`](../../../../../crates/reader-python/src/resolve/modules.rs#L4)
- [module `ikarita-reader-python::parse`](../parse.md) · approximate · `use` line · [`crates/reader-python/src/resolve/modules.rs:5`](../../../../../crates/reader-python/src/resolve/modules.rs#L5)
- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/resolve/modules.rs:6`](../../../../../crates/reader-python/src/resolve/modules.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__apps["module apps"]:::outside
  crate__ikarita_reader_python__manifest["module manifest"]:::outside
  crate__ikarita_reader_python__parse["module parse"]:::outside
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__resolve__modules["module modules"]:::this
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__apps
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__manifest
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__parse
  crate__ikarita_reader_python__resolve__modules -.-> crate__ikarita_reader_python__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
