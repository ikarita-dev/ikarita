---
type: Part
title: "module ikarita-reader-python::manifest::toml"
description: "Reads pyproject.toml (the standard form, Poetry, uv, maturin) and Pipfile with the line of each package."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-python`](../../ikarita-reader-python.md) › [module `ikarita-reader-python::manifest`](../manifest.md) › module `ikarita-reader-python::manifest::toml`

# module `ikarita-reader-python::manifest::toml`

- Kind: module
- Code: [`crates/reader-python/src/manifest/toml.rs`](../../../../../crates/reader-python/src/manifest/toml.rs)

## What it does

> Reads pyproject.toml (the standard form, Poetry, uv, maturin) and Pipfile with the line of each package.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4d469bb. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-python::paths`](../paths.md) · approximate · `use` line · [`crates/reader-python/src/manifest/toml.rs:4`](../../../../../crates/reader-python/src/manifest/toml.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_python__manifest__toml["module toml"]:::this
  crate__ikarita_reader_python__paths["module paths"]:::outside
  crate__ikarita_reader_python__manifest__toml -.-> crate__ikarita_reader_python__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
