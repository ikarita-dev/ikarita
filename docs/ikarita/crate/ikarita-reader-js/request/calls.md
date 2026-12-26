---
type: Part
title: "module ikarita-reader-js::request::calls"
description: "The routes of an App that its own code calls: exact when the path is fixed and one route has that path, else approximate."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::request`](../request.md) › module `ikarita-reader-js::request::calls`

# module `ikarita-reader-js::request::calls`

- Kind: module
- Code: [`crates/reader-js/src/request/calls.rs`](../../../../../crates/reader-js/src/request/calls.rs)

## What it does

> The routes of an App that its own code calls: exact when the path is fixed and one route has that path, else approximate.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/calls.rs:7`](../../../../../crates/reader-js/src/request/calls.rs#L7)
- [module `ikarita-reader-js::address`](../address.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/request/calls.rs:12`](../../../../../crates/reader-js/src/request/calls.rs#L12)
- [module `ikarita-reader-js::kinds`](../kinds.md) · approximate · `use` line · [`crates/reader-js/src/request/calls.rs:13`](../../../../../crates/reader-js/src/request/calls.rs#L13)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/request/calls.rs:14`](../../../../../crates/reader-js/src/request/calls.rs#L14)
- [module `ikarita-reader-js::request::steps`](steps.md) · approximate · `use` line · [`crates/reader-js/src/request/calls.rs:11`](../../../../../crates/reader-js/src/request/calls.rs#L11)

Indirect: 6 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__address["module address"]:::outside
  crate__ikarita_reader_js__kinds["module kinds"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__request__calls["module calls"]:::this
  crate__ikarita_reader_js__request__steps["module steps"]
  crate__ikarita_reader_js__request__calls -.-> crate__ikarita_model
  crate__ikarita_reader_js__request__calls -.-> crate__ikarita_reader_js__address
  crate__ikarita_reader_js__request__calls -.-> crate__ikarita_reader_js__kinds
  crate__ikarita_reader_js__request__calls -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__request__calls -.-> crate__ikarita_reader_js__request__steps
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
