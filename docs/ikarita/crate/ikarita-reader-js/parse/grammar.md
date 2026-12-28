---
type: Part
title: "module ikarita-reader-js::parse::grammar"
description: "The parsers of the reader and the grammar of a text (19a, \"The parser\"; 25a, \"The language of a block\"; D378)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::parse`](../parse.md) › module `ikarita-reader-js::parse::grammar`

# module `ikarita-reader-js::parse::grammar`

- Kind: module
- Code: [`crates/reader-js/src/parse/grammar.rs`](../../../../../crates/reader-js/src/parse/grammar.rs)

## What it does

> The parsers of the reader and the grammar of a text (19a, "The
> parser"; 25a, "The language of a block"; D378).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-js::parse::jsx_text`](jsx_text.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse/grammar.rs:6`](../../../../../crates/reader-js/src/parse/grammar.rs#L6)
- [module `ikarita-reader-js::parse::tagged`](tagged.md) · approximate · `use` line, path in the code · [`crates/reader-js/src/parse/grammar.rs:6`](../../../../../crates/reader-js/src/parse/grammar.rs#L6)
- [module `ikarita-reader-js::paths`](../paths.md) · approximate · path in the code · [`crates/reader-js/src/parse/grammar.rs:136`](../../../../../crates/reader-js/src/parse/grammar.rs#L136)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_js__parse__grammar["module grammar"]:::this
  crate__ikarita_reader_js__parse__jsx_Utext["module jsx_text"]
  crate__ikarita_reader_js__parse__tagged["module tagged"]
  crate__ikarita_reader_js__paths["module paths"]:::outside
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__parse__jsx_Utext
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__parse__tagged
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
