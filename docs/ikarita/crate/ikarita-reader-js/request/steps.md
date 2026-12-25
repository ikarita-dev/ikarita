---
type: Part
title: "module ikarita-reader-js::request::steps"
description: "The steps of a request from an address to each file that it uses (33g, \"The addresses to check\"): the page or the function that answers, the code around a page, the code before the routes, and each name that the code takes from another file."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::request`](../request.md) › module `ikarita-reader-js::request::steps`

# module `ikarita-reader-js::request::steps`

- Kind: module
- Code: [`crates/reader-js/src/request/steps.rs`](../../../../../crates/reader-js/src/request/steps.rs)

## What it does

> The steps of a request from an address to each file that it uses (33g, "The addresses to check"): the page or the function that answers, the code around a page, the code before the routes, and each name that the code takes from another file.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-js/src/request/steps.rs:5`](../../../../../crates/reader-js/src/request/steps.rs#L5)
- [module `ikarita-reader-js::blocks`](../blocks.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:8`](../../../../../crates/reader-js/src/request/steps/names.rs#L8)
- [module `ikarita-reader-js::child`](../child.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/steps.rs:7`](../../../../../crates/reader-js/src/request/steps.rs#L7)
- [module `ikarita-reader-js::kinds`](../kinds.md) · approximate · `use` line · [`crates/reader-js/src/request/steps.rs:8`](../../../../../crates/reader-js/src/request/steps.rs#L8)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:9`](../../../../../crates/reader-js/src/request/steps/names.rs#L9)
- [module `ikarita-reader-js::paths`](../paths.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/steps.rs:9`](../../../../../crates/reader-js/src/request/steps.rs#L9)
- [module `ikarita-reader-js::request::matcher`](matcher.md) · approximate · path in the code · [`crates/reader-js/src/request/steps.rs:182`](../../../../../crates/reader-js/src/request/steps.rs#L182)
- [module `ikarita-reader-js::resolve`](../resolve.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/names.rs:10`](../../../../../crates/reader-js/src/request/steps/names.rs#L10)
- [module `ikarita-reader-js::run`](../run.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-js/src/request/steps.rs:10`](../../../../../crates/reader-js/src/request/steps.rs#L10)

## Used by

- [module `ikarita-reader-js::request::calls`](calls.md) · approximate · `use` line · [`crates/reader-js/src/request/calls.rs:11`](../../../../../crates/reader-js/src/request/calls.rs#L11)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 1 part inside, 5 related parts outside and 5 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__blocks["module blocks"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__resolve["module resolve"]:::outside
  crate__ikarita_reader_js__run["module run"]:::outside
  subgraph crate__ikarita_reader_js__request__steps ["module steps"]
    crate__ikarita_reader_js__request__steps__names["module names"]
  end
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_model
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__resolve
  crate__ikarita_reader_js__request__steps__names -.-> crate__ikarita_reader_js__run
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-js::request::steps::names`](steps/names.md) · The names that the code of a file takes from another one, through the files that only pass them on: each step goes to the statement that declares the name. · uses 5, used by 0
