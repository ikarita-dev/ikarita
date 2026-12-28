---
type: Part
title: "module ikarita-reader-js::parse::jsx_text"
description: "An `&` alone in the text of JSX: `Save & Close` (19a, D1110)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::parse`](../parse.md) › module `ikarita-reader-js::parse::jsx_text`

# module `ikarita-reader-js::parse::jsx_text`

- Kind: module
- Code: [`crates/reader-js/src/parse/jsx_text.rs`](../../../../../crates/reader-js/src/parse/jsx_text.rs)

## What it does

> An `&` alone in the text of JSX: `Save & Close` (19a, D1110). JSX takes it for a sign of the text, but the grammar wants an entity such as `&amp;` and gives an error. So the reader parses the text with a space in place of the `&`.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `ikarita-reader-js::parse::grammar`](grammar.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse/grammar.rs:6`](../../../../../crates/reader-js/src/parse/grammar.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__parse__grammar["module grammar"]
  crate__ikarita_reader_js__parse__jsx_Utext["module jsx_text"]:::this
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__parse__jsx_Utext
  classDef this stroke-width:3px
```
