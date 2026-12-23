---
type: Part
title: "module ikarita-reader-js::read_calls::names"
description: "The names of a file that come from the modules `fs`, `path` and `astro/loaders`, by `import`, `require` and `import()` (28a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::read_calls`](../read_calls.md) › module `ikarita-reader-js::read_calls::names`

# module `ikarita-reader-js::read_calls::names`

- Kind: module
- Code: [`crates/reader-js/src/read_calls/names.rs`](../../../../../crates/reader-js/src/read_calls/names.rs)

## What it does

> The names of a file that come from the modules `fs`, `path` and `astro/loaders`, by `import`, `require` and `import()` (28a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::address`](../address.md) · approximate · `use` line · [`crates/reader-js/src/read_calls/names.rs:6`](../../../../../crates/reader-js/src/read_calls/names.rs#L6)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/read_calls/names.rs:7`](../../../../../crates/reader-js/src/read_calls/names.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__address["module address"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__read_Ucalls__names["module names"]:::this
  crate__ikarita_reader_js__read_Ucalls__names -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__read_Ucalls__names -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
