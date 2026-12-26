---
type: Part
title: "module ikarita-reader-js::taken"
description: "The names that a file takes from another one, and the names that it gives to an element of JSX: they say which code calls a server action."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-js`](../ikarita-reader-js.md) › module `ikarita-reader-js::taken`

# module `ikarita-reader-js::taken`

- Kind: module
- Code: [`crates/reader-js/src/taken.rs`](../../../../crates/reader-js/src/taken.rs)

## What it does

> The names that a file takes from another one, and the names that it gives to an element of JSX: they say which code calls a server action.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::blocks`](blocks.md) · approximate · path in the code · [`crates/reader-js/src/taken.rs:60`](../../../../crates/reader-js/src/taken.rs#L60)
- [module `ikarita-reader-js::parse`](parse.md) · approximate · `use` line · [`crates/reader-js/src/taken.rs:6`](../../../../crates/reader-js/src/taken.rs#L6)

Indirect: 41 more parts, through the parts above.

## Used by

- [module `ikarita-reader-js::parse`](parse.md) · approximate · path in the code · [`crates/reader-js/src/parse.rs:73`](../../../../crates/reader-js/src/parse.rs#L73)
- [module `ikarita-reader-js::request`](request.md) · approximate · 2 relations of parts inside · [`crates/reader-js/src/request/actions.rs:14`](../../../../crates/reader-js/src/request/actions.rs#L14)

Indirect: 27 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__blocks["module blocks"]
  crate__ikarita_reader_js__parse["module parse"]
  crate__ikarita_reader_js__request["module request"]
  crate__ikarita_reader_js__taken["module taken"]:::this
  crate__ikarita_reader_js__parse -.-> crate__ikarita_reader_js__taken
  crate__ikarita_reader_js__request -.-> crate__ikarita_reader_js__taken
  crate__ikarita_reader_js__taken -.-> crate__ikarita_reader_js__blocks
  crate__ikarita_reader_js__taken -.-> crate__ikarita_reader_js__parse
  classDef this stroke-width:3px
```
