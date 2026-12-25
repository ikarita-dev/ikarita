---
type: Part
title: "module ikarita-reader-js::request::steps::names"
description: "The names that the code of a file takes from another one, through the files that only pass them on: each step goes to the statement that declares the name."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-js`](../../../ikarita-reader-js.md) › [module `ikarita-reader-js::request`](../../request.md) › [module `ikarita-reader-js::request::steps`](../steps.md) › module `ikarita-reader-js::request::steps::names`

# module `ikarita-reader-js::request::steps::names`

- Kind: module
- Code: [`crates/reader-js/src/request/steps/names.rs`](../../../../../../crates/reader-js/src/request/steps/names.rs)

## What it does

> The names that the code of a file takes from another one, through the files that only pass them on: each step goes to the statement that declares the name.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/steps/names.rs:5`](../../../../../../crates/reader-js/src/request/steps/names.rs#L5)
- [module `ikarita-reader-js::blocks`](../../blocks.md) · approximate · `use` line · [`crates/reader-js/src/request/steps/names.rs:8`](../../../../../../crates/reader-js/src/request/steps/names.rs#L8)
- [module `ikarita-reader-js::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-js/src/request/steps/names.rs:9`](../../../../../../crates/reader-js/src/request/steps/names.rs#L9)
- [module `ikarita-reader-js::resolve`](../../resolve.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/steps/names.rs:10`](../../../../../../crates/reader-js/src/request/steps/names.rs#L10)
- [module `ikarita-reader-js::run`](../../run.md) · approximate · `use` line · [`crates/reader-js/src/request/steps/names.rs:11`](../../../../../../crates/reader-js/src/request/steps/names.rs#L11)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__blocks["module blocks"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__request__steps__names["module names"]:::this
  crate__ikarita_reader_js__resolve["module resolve"]:::outside
  crate__ikarita_reader_js__run["module run"]:::outside
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_model
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__run
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
