---
type: Part
title: "module ikarita-reader-js::address::route"
description: "The calls of a file that can reach a route of its own App: the whole path with a hole for each part that only the run gives, and the small functions of the App that pass a path on to a request."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::address`](../address.md) › module `ikarita-reader-js::address::route`

# module `ikarita-reader-js::address::route`

- Kind: module
- Code: [`crates/reader-js/src/address/route.rs`](../../../../../crates/reader-js/src/address/route.rs)

## What it does

> The calls of a file that can reach a route of its own App: the whole path with a hole for each part that only the run gives, and the small functions of the App that pass a path on to a request.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line · [`crates/reader-js/src/address/route.rs:5`](../../../../../crates/reader-js/src/address/route.rs#L5)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/address/route.rs:10`](../../../../../crates/reader-js/src/address/route.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_js__address__route["module route"]:::this
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__address__route -.-> crate__ikarita_model
  crate__ikarita_reader_js__address__route -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
