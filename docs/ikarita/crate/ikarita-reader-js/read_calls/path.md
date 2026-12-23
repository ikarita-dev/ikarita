---
type: Part
title: "module ikarita-reader-js::read_calls::path"
description: "The path of an expression, as far as the code fixes it (28a): a string, a template, `+`, `path.join`, `path.resolve` and the names of the same file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::read_calls`](../read_calls.md) › module `ikarita-reader-js::read_calls::path`

# module `ikarita-reader-js::read_calls::path`

- Kind: module
- Code: [`crates/reader-js/src/read_calls/path.rs`](../../../../../crates/reader-js/src/read_calls/path.rs)

## What it does

> The path of an expression, as far as the code fixes it (28a): a string, a template, `+`, `path.join`, `path.resolve` and the names of the same file.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::address`](../address.md) · approximate · `use` line · [`crates/reader-js/src/read_calls/path.rs:8`](../../../../../crates/reader-js/src/read_calls/path.rs#L8)
- [module `ikarita-reader-js::literal`](../literal.md) · approximate · path in the code · [`crates/reader-js/src/read_calls/path.rs:158`](../../../../../crates/reader-js/src/read_calls/path.rs#L158)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/read_calls/path.rs:9`](../../../../../crates/reader-js/src/read_calls/path.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__address["module address"]:::outside
  crate__ikarita_reader_js__literal["module literal"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__read_Ucalls__path["module path"]:::this
  crate__ikarita_reader_js__read_Ucalls__path -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__read_Ucalls__path -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__read_Ucalls__path -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
