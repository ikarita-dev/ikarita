---
type: Part
title: "module ikarita-reader-js::literal"
description: "The value of an escape sequence of a string of JavaScript, for a module name with a fixed text (19c)."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::literal`

# module `ikarita-reader-js::literal`

- Kind: module
- Code: [`crates/reader-js/src/literal.rs`](../../../../crates/reader-js/src/literal.rs)

## What it does

> The value of an escape sequence of a string of JavaScript, for a
> module name with a fixed text (19c).

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-js::address`](address.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/address/head.rs:139`](../../../../crates/reader-js/src/address/head.rs#L139)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:269`](../../../../crates/reader-js/src/parse.rs#L269)
- [module `ikarita-reader-js::read_calls`](read_calls.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/read_calls/path.rs:158`](../../../../crates/reader-js/src/read_calls/path.rs#L158)

Indirect: 17 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__address["module address"]
  crate__ikarita_reader_js__literal["module literal"]:::this
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__read_Ucalls["module read_calls"]
  crate__ikarita_reader_js__address -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__literal
  crate__ikarita_reader_js__read_Ucalls -.-> crate__ikarita_reader_js__literal
  classDef this stroke-width:3px
```
