---
type: Part
title: "module ikarita-reader-php::request::data::joins"
description: "The tables that a query reads together with its own one: the joins, the associations of CakePHP and the relations of Laravel, with the table between two (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::joins`

# module `ikarita-reader-php::request::data::joins`

- Kind: module
- Code: [`crates/reader-php/src/request/data/joins.rs`](../../../../../../crates/reader-php/src/request/data/joins.rs)

## What it does

> The tables that a query reads together with its own one: the joins, the associations of CakePHP and the relations of Laravel, with the table between two (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/joins.rs:6`](../../../../../../crates/reader-php/src/request/data/joins.rs#L6)
- [module `ikarita-reader-php::request::data::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-php/src/request/data/joins.rs:3`](../../../../../../crates/reader-php/src/request/data/joins.rs#L3)
- [module `ikarita-reader-php::request::data::names`](names.md) · approximate · `use` line · [`crates/reader-php/src/request/data/joins.rs:4`](../../../../../../crates/reader-php/src/request/data/joins.rs#L4)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__data__joins["module joins"]:::this
  crate__ikarita_reader_php__request__data__lookup["module lookup"]
  crate__ikarita_reader_php__request__data__names["module names"]
  crate__ikarita_reader_php__request__data__joins -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__data__joins -.-> crate__ikarita_reader_php__request__data__lookup
  crate__ikarita_reader_php__request__data__joins -.-> crate__ikarita_reader_php__request__data__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
