---
type: Part
title: "module ikarita-reader-js::sign_in::adapter"
description: "The tables that the app gives to its sign-in library: the ones in the schema of its adapter (35c)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::sign_in`](../sign_in.md) › module `ikarita-reader-js::sign_in::adapter`

# module `ikarita-reader-js::sign_in::adapter`

- Kind: module
- Code: [`crates/reader-js/src/sign_in/adapter.rs`](../../../../../crates/reader-js/src/sign_in/adapter.rs)

## What it does

> The tables that the app gives to its sign-in library: the ones in the schema of its adapter (35c). The library reads and writes them by itself.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::blocks`](../blocks.md) · approximate · `use` line · [`crates/reader-js/src/sign_in/adapter.rs:8`](../../../../../crates/reader-js/src/sign_in/adapter.rs#L8)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/sign_in/adapter.rs:9`](../../../../../crates/reader-js/src/sign_in/adapter.rs#L9)

## Used by

- [module `ikarita-reader-js::parse`](../parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:77`](../../../../../crates/reader-js/src/parse.rs#L77)
- [module `ikarita-reader-js::request`](../request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/library.rs:14`](../../../../../crates/reader-js/src/request/steps/library.rs#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__request["module request"]:::outside
  crate__ikarita_reader_js__sign_Uin__adapter["module adapter"]:::this
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__sign_Uin__adapter
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__sign_Uin__adapter
  crate__ikarita_reader_js__sign_Uin__adapter -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__sign_Uin__adapter -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
