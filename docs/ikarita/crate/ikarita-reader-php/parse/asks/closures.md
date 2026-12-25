---
type: Part
title: "module ikarita-reader-php::parse::asks::closures"
description: "What the closures of a call get: a row of a list, or the query of the object (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::parse`](../../parse.md) › [module `ikarita-reader-php::parse::asks`](../asks.md) › module `ikarita-reader-php::parse::asks::closures`

# module `ikarita-reader-php::parse::asks::closures`

- Kind: module
- Code: [`crates/reader-php/src/parse/asks/closures.rs`](../../../../../../crates/reader-php/src/parse/asks/closures.rs)

## What it does

> What the closures of a call get: a row of a list, or the query of the object (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse::asks::joins`](joins.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/closures.rs:7`](../../../../../../crates/reader-php/src/parse/asks/closures.rs#L7)
- [module `ikarita-reader-php::parse::inside`](../inside.md) · approximate · `use` line · [`crates/reader-php/src/parse/asks/closures.rs:9`](../../../../../../crates/reader-php/src/parse/asks/closures.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse__asks__closures["module closures"]:::this
  crate__ikarita_reader_php__parse__asks__joins["module joins"]
  crate__ikarita_reader_php__parse__inside["module inside"]:::outside
  crate__ikarita_reader_php__parse__asks__closures -.-> crate__ikarita_reader_php__parse__asks__joins
  crate__ikarita_reader_php__parse__asks__closures -.-> crate__ikarita_reader_php__parse__inside
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
