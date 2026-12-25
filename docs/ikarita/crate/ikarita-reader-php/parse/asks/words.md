---
type: Part
title: "module ikarita-reader-php::parse::asks::words"
description: "The fixed words of a call that name a table, a relation or a class; no other text of the code (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::asks`](../asks.md) › module `ikarita-reader-php::parse::asks::words`

# module `ikarita-reader-php::parse::asks::words`

- Kind: module
- Code: [`crates/reader-php/src/parse/asks/words.rs`](../../../../../../crates/reader-php/src/parse/asks/words.rs)

## What it does

> The fixed words of a call that name a table, a relation or a class; no other text of the code (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::asks::joins`](joins.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/words.rs:6`](../../../../../../crates/reader-php/src/parse/asks/words.rs#L6)
- [module `ikarita-reader-php::parse::eval`](../eval.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/words.rs:7`](../../../../../../crates/reader-php/src/parse/asks/words.rs#L7)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__asks__joins["module joins"]
  crate__ikarita_reader_php__parse__asks__words["module words"]:::this
  crate__ikarita_reader_php__parse__eval["module eval"]:::outside
  crate__ikarita_reader_php__parse__asks__words -.-> crate__ikarita_reader_php__parse__asks__joins
  crate__ikarita_reader_php__parse__asks__words -.-> crate__ikarita_reader_php__parse__eval
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
