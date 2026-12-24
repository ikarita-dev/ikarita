---
type: Part
title: "module ikarita-reader-php::request::data::cake"
description: "The calls of CakePHP that read and write a table (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::cake`

# module `ikarita-reader-php::request::data::cake`

- Kind: module
- Code: [`crates/reader-php/src/request/data/cake.rs`](../../../../../../crates/reader-php/src/request/data/cake.rs)

## What it does

> The calls of CakePHP that read and write a table (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/cake.rs:5`](../../../../../../crates/reader-php/src/request/data/cake.rs#L5)
- [module `ikarita-reader-php::request::data::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-php/src/request/data/cake.rs:3`](../../../../../../crates/reader-php/src/request/data/cake.rs#L3)
- [module `ikarita-reader-php::request::data::names`](names.md) · approximate · path in the code · [`crates/reader-php/src/request/data/cake.rs:247`](../../../../../../crates/reader-php/src/request/data/cake.rs#L247)

Indirect: 5 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__data__cake["module cake"]:::this
  crate__ikarita_reader_php__request__data__lookup["module lookup"]
  crate__ikarita_reader_php__request__data__names["module names"]
  crate__ikarita_reader_php__request__data__cake -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__data__cake -.-> crate__ikarita_reader_php__request__data__lookup
  crate__ikarita_reader_php__request__data__cake -.-> crate__ikarita_reader_php__request__data__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
