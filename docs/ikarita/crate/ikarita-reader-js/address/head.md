---
type: Part
title: "module ikarita-reader-js::address::head"
description: "The head of an expression (22a, \"The request rule\"): its address at the start, through templates, `+`, default values, calls and the bindings of the same file, at most 4 names."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::address`](../address.md) › module `ikarita-reader-js::address::head`

# module `ikarita-reader-js::address::head`

- Kind: module
- Code: [`crates/reader-js/src/address/head.rs`](../../../../../crates/reader-js/src/address/head.rs)

## What it does

> The head of an expression (22a, "The request rule"): its address at
> the start, through templates, `+`, default values, calls and the
> bindings of the same file, at most 4 names.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::env`](../env.md) · approximate · path in the code · [`crates/reader-js/src/address/head.rs:96`](../../../../../crates/reader-js/src/address/head.rs#L96)
- [module `ikarita-reader-js::literal`](../literal.md) · approximate · path in the code · [`crates/reader-js/src/address/head.rs:139`](../../../../../crates/reader-js/src/address/head.rs#L139)
- [module `ikarita-reader-js::parse`](../parse.md) · approximate · `use` line · [`crates/reader-js/src/address/head.rs:10`](../../../../../crates/reader-js/src/address/head.rs#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__address__head["module head"]:::this
  crate__ikarita_reader_js__env["module env"]:::outside
  crate__ikarita_reader_js__literal["module literal"]:::outside
  crate__ikarita_reader_js__parse["module parse"]:::outside
  crate__ikarita_reader_js__address__head -.-> crate__ikarita_reader_js__env
  crate__ikarita_reader_js__address__head -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__address__head -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
