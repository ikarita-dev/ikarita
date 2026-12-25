---
type: Part
title: "module ikarita-reader-php::request::data::names"
description: "The name of a table from the name of a class, as CakePHP and Laravel make it (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::names`

# module `ikarita-reader-php::request::data::names`

- Kind: module
- Code: [`crates/reader-php/src/request/data/names.rs`](../../../../../../crates/reader-php/src/request/data/names.rs)

## What it does

> The name of a table from the name of a class, as CakePHP and Laravel make it (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::cake`](../../cake.md) · approximate · `use` line · [`crates/reader-php/src/request/data/names.rs:3`](../../../../../../crates/reader-php/src/request/data/names.rs#L3)

## Used by

- [module `ikarita-reader-php::request::data::cake`](cake.md) · approximate · path in the code · [`crates/reader-php/src/request/data/cake.rs:250`](../../../../../../crates/reader-php/src/request/data/cake.rs#L250)
- [module `ikarita-reader-php::request::data::follow`](follow.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/follow.rs:4`](../../../../../../crates/reader-php/src/request/data/follow.rs#L4)
- [module `ikarita-reader-php::request::data::joins`](joins.md) · approximate · `use` line · [`crates/reader-php/src/request/data/joins.rs:4`](../../../../../../crates/reader-php/src/request/data/joins.rs#L4)
- [module `ikarita-reader-php::request::data::laravel`](laravel.md) · approximate · `use` line · [`crates/reader-php/src/request/data/laravel.rs:5`](../../../../../../crates/reader-php/src/request/data/laravel.rs#L5)
- [module `ikarita-reader-php::request::data::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-php/src/request/data/lookup.rs:8`](../../../../../../crates/reader-php/src/request/data/lookup.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__cake["module cake"]:::outside
  crate__ikarita_reader_php__request__data__cake["module cake"]
  crate__ikarita_reader_php__request__data__follow["module follow"]
  crate__ikarita_reader_php__request__data__joins["module joins"]
  crate__ikarita_reader_php__request__data__laravel["module laravel"]
  crate__ikarita_reader_php__request__data__lookup["module lookup"]
  crate__ikarita_reader_php__request__data__names["module names"]:::this
  crate__ikarita_reader_php__request__data__cake -.-> crate__ikarita_reader_php__request__data__names
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__request__data__names
  crate__ikarita_reader_php__request__data__joins -.-> crate__ikarita_reader_php__request__data__names
  crate__ikarita_reader_php__request__data__laravel -.-> crate__ikarita_reader_php__request__data__names
  crate__ikarita_reader_php__request__data__lookup -.-> crate__ikarita_reader_php__request__data__names
  crate__ikarita_reader_php__request__data__names -.-> crate__ikarita_reader_php__cake
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
