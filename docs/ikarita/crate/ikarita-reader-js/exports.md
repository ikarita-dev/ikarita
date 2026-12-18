---
type: Part
title: "module ikarita-reader-js::exports"
description: "`exports` and `imports` of a `package.json`, and the patterns of the paths of `tsconfig.json` (19c, \"Exports and imports\", \"The paths of tsconfig\"): the keys with their targets, and the key that a module name matches."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::exports`

# module `ikarita-reader-js::exports`

- Kind: module
- Code: [`crates/reader-js/src/exports.rs`](../../../../crates/reader-js/src/exports.rs)

## What it does

> `exports` and `imports` of a `package.json`, and the patterns of the
> paths of `tsconfig.json` (19c, "Exports and imports", "The paths of
> tsconfig"): the keys with their targets, and the key that a module
> name matches.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/exports.rs:6`](../../../../crates/reader-js/src/exports.rs#L6)

## Used by

- [module `ikarita-reader-js::manifest`](manifest.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/manifest.rs:7`](../../../../crates/reader-js/src/manifest.rs#L7)
- [module `ikarita-reader-js::tsconfig`](tsconfig.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/tsconfig.rs:11`](../../../../crates/reader-js/src/tsconfig.rs#L11)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_js__exports["module exports"]:::this
  crate__ikarita_reader_js__manifest["module manifest"]
  crate__ikarita_reader_js__tsconfig["module tsconfig"]
  crate__ikarita_reader_js__exports -.-> crate__ikarita_jsonc
  crate__ikarita_reader_js__manifest -.-> crate__ikarita_reader_js__exports
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_reader_js__exports
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
