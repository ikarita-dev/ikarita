---
type: Part
title: "module ikarita-reader-js::resolve::package"
description: "The steps of the resolution that read a `package.json` (19c, steps 4 and 6): a key of `imports`, and a package of the repository with its `exports`, its fields and its `outDir`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::resolve`](../resolve.md) › module `ikarita-reader-js::resolve::package`

# module `ikarita-reader-js::resolve::package`

- Kind: module
- Code: [`crates/reader-js/src/resolve/package.rs`](../../../../../crates/reader-js/src/resolve/package.rs)

## What it does

> The steps of the resolution that read a `package.json` (19c, steps 4
> and 6): a key of `imports`, and a package of the repository with its
> `exports`, its fields and its `outDir`.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::paths`](../paths.md) · approximate · `use` line · [`crates/reader-js/src/resolve/package.rs:6`](../../../../../crates/reader-js/src/resolve/package.rs#L6)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__paths["module paths"]:::outside
  crate__ikarita_reader_js__resolve__package["module package"]:::this
  crate__ikarita_reader_js__resolve__package -.-> crate__ikarita_reader_js__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
