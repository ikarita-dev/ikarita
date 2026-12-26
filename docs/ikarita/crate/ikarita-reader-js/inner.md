---
type: Part
title: "module ikarita-reader-js::inner"
description: "What is inside one statement at the top of a file: the functions that an object holds by name, and the calls that can start a sign-in."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::inner`

# module `ikarita-reader-js::inner`

- Kind: module
- Code: [`crates/reader-js/src/inner.rs`](../../../../crates/reader-js/src/inner.rs)

## What it does

> What is inside one statement at the top of a file: the functions that an object holds by name, and the calls that can start a sign-in. The way of one address needs them: who uses `users.find` does not run `users.remove` (35c).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/inner.rs:6`](../../../../crates/reader-js/src/inner.rs#L6)
- [module `ikarita-reader-js::loads`](loads.md) · approximate · `use` line · [`crates/reader-js/src/inner.rs:7`](../../../../crates/reader-js/src/inner.rs#L7)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/inner.rs:8`](../../../../crates/reader-js/src/inner.rs#L8)
- [module `ikarita-reader-js::sign_in`](sign_in.md) · approximate · path in the code · [`crates/reader-js/src/inner.rs:199`](../../../../crates/reader-js/src/inner.rs#L199)

Indirect: 39 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/blocks.rs:8`](../../../../crates/reader-js/src/blocks.rs#L8)
- [module `ikarita-reader-js::request`](request.md) · approximate · 1 relation of a part inside · [`crates/reader-js/src/request/steps/library.rs:11`](../../../../crates/reader-js/src/request/steps/library.rs#L11)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__inner["module inner"]:::this
  crate__ikarita_reader_js__loads["module loads"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__sign_Uin["module sign_in"]
  crate__ikarita_reader_js__blocks -.-> crate__ikarita_reader_js__inner
  crate__ikarita_reader_js__inner -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__inner -.-> crate__ikarita_reader_js__loads
  crate__ikarita_reader_js__inner -.-> crate__ikarita_reader_js__parse
  crate__ikarita_reader_js__inner -.-> crate__ikarita_reader_js__sign_Uin
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__inner
  classDef this stroke-width:3px
```
