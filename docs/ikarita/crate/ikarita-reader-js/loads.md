---
type: Part
title: "module ikarita-reader-js::loads"
description: "The modules that the code loads by a call, `await import(\"./x\")`, and the names that it takes from them."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::loads`

# module `ikarita-reader-js::loads`

- Kind: module
- Code: [`crates/reader-js/src/loads.rs`](../../../../crates/reader-js/src/loads.rs)

## What it does

> The modules that the code loads by a call, `await import("./x")`, and the names that it takes from them.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · path in the code · [`crates/reader-js/src/loads.rs:60`](../../../../crates/reader-js/src/loads.rs#L60)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/loads.rs:6`](../../../../crates/reader-js/src/loads.rs#L6)

Indirect: 39 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/blocks.rs:9`](../../../../crates/reader-js/src/blocks.rs#L9)
- [module `ikarita-reader-js::inner`](inner.md) · approximate · `use` line · [`crates/reader-js/src/inner.rs:7`](../../../../crates/reader-js/src/inner.rs#L7)
- [module `ikarita-reader-js::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/links.rs:8`](../../../../crates/reader-js/src/request/steps/links.rs#L8)

Indirect: 24 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__inner["module inner"]
  crate__ikarita_reader_js__loads["module loads"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__blocks -.-> crate__ikarita_reader_js__loads
  crate__ikarita_reader_js__inner -.-> crate__ikarita_reader_js__loads
  crate__ikarita_reader_js__loads -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__loads -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__loads
  classDef this stroke-width:3px
```
