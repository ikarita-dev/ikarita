---
type: Part
title: "module ikarita-reader-js::workers"
description: "The Wrangler files, as the TypeScript and JavaScript reader reads them (19a): by the rules of 06a for the files and their order of preference, and only the keys `main` and the served folder of each scope."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::workers`

# module `ikarita-reader-js::workers`

- Kind: module
- Code: [`crates/reader-js/src/workers.rs`](../../../../crates/reader-js/src/workers.rs)

## What it does

> The Wrangler files, as the TypeScript and JavaScript reader reads them
> (19a): by the rules of 06a for the files and their order of preference,
> and only the keys `main` and the served folder of each scope. The
> reader reads them itself, because no reader reads the facts of another
> one (D78). A file that cannot be read gives nothing here: the Wrangler
> reader stops the tool for it (06a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · path in the code · [`crates/reader-js/src/workers.rs:117`](../../../../crates/reader-js/src/workers.rs#L117)
- [module `ikarita-reader-js::manifest`](manifest.md) · approximate · `use` line · [`crates/reader-js/src/workers.rs:10`](../../../../crates/reader-js/src/workers.rs#L10)
- [module `ikarita-reader-js::paths`](paths.md) · approximate · `use` line · [`crates/reader-js/src/workers.rs:11`](../../../../crates/reader-js/src/workers.rs#L11)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-js::scan`](scan.md) · approximate · `use` line · [`crates/reader-js/src/scan.rs:13`](../../../../crates/reader-js/src/scan.rs#L13)

Indirect: 18 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_js__manifest["module manifest"]
  crate__ikarita_reader_js__paths["module paths"]
  crate__ikarita_reader_js__scan["module scan"]
  crate__ikarita_reader_js__workers["module workers"]:::this
  crate__ikarita_reader_js__scan -.-> crate__ikarita_reader_js__workers
  crate__ikarita_reader_js__workers -.-> crate__ikarita_jsonc
  crate__ikarita_reader_js__workers -.-> crate__ikarita_reader_js__manifest
  crate__ikarita_reader_js__workers -.-> crate__ikarita_reader_js__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
