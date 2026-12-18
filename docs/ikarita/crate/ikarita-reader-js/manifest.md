---
type: Part
title: "module ikarita-reader-js::manifest"
description: "The configuration files that the reader reads as data (19a): the keys of a `package.json`, and the read of a JSON file with its limits."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::manifest`

# module `ikarita-reader-js::manifest`

- Kind: module
- Code: [`crates/reader-js/src/manifest.rs`](../../../../crates/reader-js/src/manifest.rs)

## What it does

> The configuration files that the reader reads as data (19a): the keys
> of a `package.json`, and the read of a JSON file with its limits. A
> file that cannot be read counts as `{}` (D228).

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/manifest.rs:5`](../../../../crates/reader-js/src/manifest.rs#L5)
- [module `ikarita-reader-js::exports`](exports.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/manifest.rs:7`](../../../../crates/reader-js/src/manifest.rs#L7)

## Used by

- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/scan.rs:11`](../../../../crates/reader-js/src/scan.rs#L11)
- [module `ikarita-reader-js::tsconfig`](tsconfig.md) · approximate · `use` line · [`crates/reader-js/src/tsconfig.rs:12`](../../../../crates/reader-js/src/tsconfig.rs#L12)
- [module `ikarita-reader-js::vercel`](vercel.md) · approximate · `use` line · [`crates/reader-js/src/vercel.rs:16`](../../../../crates/reader-js/src/vercel.rs#L16)
- [module `ikarita-reader-js::word`](word.md) · approximate · `use` line · [`crates/reader-js/src/word.rs:10`](../../../../crates/reader-js/src/word.rs#L10)
- [module `ikarita-reader-js::workers`](workers.md) · approximate · `use` line · [`crates/reader-js/src/workers.rs:10`](../../../../crates/reader-js/src/workers.rs#L10)

Indirect: 14 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_js__exports["module exports"]
  crate__ikarita_reader_js__manifest["module manifest"]:::this
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__tsconfig["module tsconfig"]
  crate__ikarita_reader_js__vercel["module vercel"]
  crate__ikarita_reader_js__word["module word"]
  crate__ikarita_reader_js__workers["module workers"]
  crate__ikarita_reader_js__manifest -.-> crate__ikarita_jsonc
  crate__ikarita_reader_js__manifest -.-> crate__ikarita_reader_js__exports
  crate__ikarita_reader_js__scan -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__vercel -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__word -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__workers -.-> crate__ikarita_reader_js__manifest
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
