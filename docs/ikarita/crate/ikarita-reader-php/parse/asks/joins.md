---
type: Part
title: "module ikarita-reader-php::parse::asks::joins"
description: "The tables that a call joins to a query, as a text or as another query, also when the code builds the list in a variable of the same function (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::asks`](../asks.md) › module `ikarita-reader-php::parse::asks::joins`

# module `ikarita-reader-php::parse::asks::joins`

- Kind: module
- Code: [`crates/reader-php/src/parse/asks/joins.rs`](../../../../../../crates/reader-php/src/parse/asks/joins.rs)

## What it does

> The tables that a call joins to a query, as a text or as another query, also when the code builds the list in a variable of the same function (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::inside`](../inside.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/joins.rs:7`](../../../../../../crates/reader-php/src/parse/asks/joins.rs#L7)

## Used by

- [module `ikarita-reader-php::parse::asks::closures`](closures.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/closures.rs:7`](../../../../../../crates/reader-php/src/parse/asks/closures.rs#L7)
- [module `ikarita-reader-php::parse::asks::words`](words.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/words.rs:6`](../../../../../../crates/reader-php/src/parse/asks/words.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__asks__closures["module closures"]
  crate__ikarita_reader_php__parse__asks__joins["module joins"]:::this
  crate__ikarita_reader_php__parse__asks__words["module words"]
  crate__ikarita_reader_php__parse__inside["module inside"]:::outside
  crate__ikarita_reader_php__parse__asks__closures -.-> crate__ikarita_reader_php__parse__asks__joins
  crate__ikarita_reader_php__parse__asks__joins -.-> crate__ikarita_reader_php__parse__inside
  crate__ikarita_reader_php__parse__asks__words -.-> crate__ikarita_reader_php__parse__asks__joins
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
