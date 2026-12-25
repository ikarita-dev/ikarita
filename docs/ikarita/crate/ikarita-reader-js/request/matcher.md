---
type: Part
title: "module ikarita-reader-js::request::matcher"
description: "The routes that the code before the routes runs for: the patterns of its `matcher`, against each page and each route of the App."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::request`](../request.md) › module `ikarita-reader-js::request::matcher`

# module `ikarita-reader-js::request::matcher`

- Kind: module
- Code: [`crates/reader-js/src/request/matcher.rs`](../../../../../crates/reader-js/src/request/matcher.rs)

## What it does

> The routes that the code before the routes runs for: the patterns of its `matcher`, against each page and each route of the App.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/matcher.rs:6`](../../../../../crates/reader-js/src/request/matcher.rs#L6)
- [module `ikarita-reader-js::kinds`](../kinds.md) · approximate · `use` line · [`crates/reader-js/src/request/matcher.rs:10`](../../../../../crates/reader-js/src/request/matcher.rs#L10)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/request/matcher.rs:11`](../../../../../crates/reader-js/src/request/matcher.rs#L11)
- [module `ikarita-reader-js::paths`](../paths.md) · approximate · `use` line · [`crates/reader-js/src/request/matcher.rs:12`](../../../../../crates/reader-js/src/request/matcher.rs#L12)

## Used by

- [module `ikarita-reader-js::request::steps`](steps.md) · approximate · path in the code · [`crates/reader-js/src/request/steps.rs:182`](../../../../../crates/reader-js/src/request/steps.rs#L182)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__kinds["module kinds"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__paths["module paths"]:::outside
  crate__ikarita_reader_js__request__matcher["module matcher"]:::this
  crate__ikarita_reader_js__request__steps["module steps"]
  crate__ikarita_reader_js__request__matcher -.-> crate__ikarita_model
  crate__ikarita_reader_js__request__matcher -.-> crate__ikarita_reader_js__kinds
  crate__ikarita_reader_js__request__matcher -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__request__matcher -.-> crate__ikarita_reader_js__paths
  crate__ikarita_reader_js__request__steps -.-> crate__ikarita_reader_js__request__matcher
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
