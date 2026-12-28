---
type: Part
title: "module ikarita-reader-js::parse::tagged"
description: "A template with a type before it: `` prisma.$queryRaw<Room[]>`SELECT …` `` (19a, D1109)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-js`](../../ikarita-reader-js.md) › [module `ikarita-reader-js::parse`](../parse.md) › module `ikarita-reader-js::parse::tagged`

# module `ikarita-reader-js::parse::tagged`

- Kind: module
- Code: [`crates/reader-js/src/parse/tagged.rs`](../../../../../crates/reader-js/src/parse/tagged.rs)

## What it does

> A template with a type before it: `` prisma.$queryRaw<Room[]>`SELECT …` `` (19a, D1109). The grammar of TypeScript does not know this form: it gives an error, or two comparisons with no error. So the reader parses the text with spaces in place of the type.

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
  crate__ikarita_reader_js__parse__tagged["module tagged"]:::this
  crate__ikarita_reader_js__parse__grammar -.-> crate__ikarita_reader_js__parse__tagged
  classDef this stroke-width:3px
```
