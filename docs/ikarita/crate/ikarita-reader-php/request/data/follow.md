---
type: Part
title: "module ikarita-reader-php::request::data::follow"
description: "The values of one method, in the order of its code, and the result of a method that it calls (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::follow`

# module `ikarita-reader-php::request::data::follow`

- Kind: module
- Code: [`crates/reader-php/src/request/data/follow.rs`](../../../../../../crates/reader-php/src/request/data/follow.rs)

## What it does

> The values of one method, in the order of its code, and the result of a method that it calls (35a).

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/follow.rs:5`](../../../../../../crates/reader-php/src/request/data/follow.rs#L5)
- [module `ikarita-reader-php::request::data::here`](here.md) · approximate · `use` line · [`crates/reader-php/src/request/data/follow.rs:3`](../../../../../../crates/reader-php/src/request/data/follow.rs#L3)
- [module `ikarita-reader-php::request::data::laravel`](laravel.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/follow.rs:4`](../../../../../../crates/reader-php/src/request/data/follow.rs#L4)
- [module `ikarita-reader-php::request::data::names`](names.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/follow.rs:4`](../../../../../../crates/reader-php/src/request/data/follow.rs#L4)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__data__follow["module follow"]:::this
  crate__ikarita_reader_php__request__data__here["module here"]
  crate__ikarita_reader_php__request__data__laravel["module laravel"]
  crate__ikarita_reader_php__request__data__names["module names"]
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__request__data__here
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__request__data__laravel
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__request__data__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
