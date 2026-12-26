---
type: Part
title: "module ikarita-reader-js::tsconfig"
description: "The configuration of TypeScript of a file (19c, \"The paths of tsconfig\"): its `tsconfig.json` or `jsconfig.json`, with the files that it extends or references, and `baseUrl`, `paths`, `outDir` and `rootDir`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::tsconfig`

# module `ikarita-reader-js::tsconfig`

- Kind: module
- Code: [`crates/reader-js/src/tsconfig.rs`](../../../../crates/reader-js/src/tsconfig.rs)

## What it does

> The configuration of TypeScript of a file (19c, "The paths of
> tsconfig"): its `tsconfig.json` or `jsconfig.json`, with the files that
> it extends or references, and `baseUrl`, `paths`, `outDir` and
> `rootDir`. The reader evaluates no `include`, `exclude` or `files`.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/tsconfig.rs:9`](../../../../crates/reader-js/src/tsconfig.rs#L9)
- [module `ikarita-reader-js::exports`](exports.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/tsconfig.rs:11`](../../../../crates/reader-js/src/tsconfig.rs#L11)
- [module `ikarita-reader-js::manifest`](manifest.md) · approximate · `use` line · [`crates/reader-js/src/tsconfig.rs:12`](../../../../crates/reader-js/src/tsconfig.rs#L12)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/tsconfig.rs:13`](../../../../crates/reader-js/src/tsconfig.rs#L13)
- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/tsconfig.rs:14`](../../../../crates/reader-js/src/tsconfig.rs#L14)

Indirect: 16 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::clients`](clients.md) · approximate · `use` line · [`crates/reader-js/src/clients.rs:7`](../../../../crates/reader-js/src/clients.rs#L7)
- [module `ikarita-reader-js::packages`](packages.md) · approximate · `use` line · [`crates/reader-js/src/packages.rs:21`](../../../../crates/reader-js/src/packages.rs#L21)
- [module `ikarita-reader-js::resolve`](resolve.md) · approximate · `use` line · [`crates/reader-js/src/resolve.rs:12`](../../../../crates/reader-js/src/resolve.rs#L12)
- [module `ikarita-reader-js::run`](run.md) · approximate · `use` line · [`crates/reader-js/src/run.rs:17`](../../../../crates/reader-js/src/run.rs#L17)

Indirect: 37 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_js__clients["module clients"]
  crate__ikarita_reader_js__exports["module exports"]
  crate__ikarita_reader_js__manifest["module manifest"]
  crate__ikarita_reader_js__packages["module packages"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__resolve["module resolve"]
  crate__ikarita_reader_js__run["module run"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__tsconfig["module tsconfig"]:::this
  crate__ikarita_reader_js__clients -.-> crate__ikarita_reader_js__tsconfig
  crate__ikarita_reader_js__packages -.-> crate__ikarita_reader_js__tsconfig
  crate__ikarita_reader_js__resolve -.-> crate__ikarita_reader_js__tsconfig
  crate__ikarita_reader_js__run -.-> crate__ikarita_reader_js__tsconfig
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_jsonc
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_reader_js__exports
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__tsconfig -.-> crate__ikarita_reader_js__scan
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
