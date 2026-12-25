---
type: Part
title: "module ikarita-reader-php::request::data::laravel"
description: "The calls of Laravel that read and write a table (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::laravel`

# module `ikarita-reader-php::request::data::laravel`

- Kind: module
- Code: [`crates/reader-php/src/request/data/laravel.rs`](../../../../../../crates/reader-php/src/request/data/laravel.rs)

## What it does

> The calls of Laravel that read and write a table (35a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/laravel.rs:3`](../../../../../../crates/reader-php/src/request/data/laravel.rs#L3)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-php/src/request/data/laravel.rs:7`](../../../../../../crates/reader-php/src/request/data/laravel.rs#L7)
- [module `ikarita-reader-php::request::data::names`](names.md) · approximate · `use` line · [`crates/reader-php/src/request/data/laravel.rs:5`](../../../../../../crates/reader-php/src/request/data/laravel.rs#L5)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-php::request::data::follow`](follow.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/follow.rs:4`](../../../../../../crates/reader-php/src/request/data/follow.rs#L4)
- [module `ikarita-reader-php::request::data::lookup`](lookup.md) · approximate · `use` line · [`crates/reader-php/src/request/data/lookup.rs:7`](../../../../../../crates/reader-php/src/request/data/lookup.rs#L7)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__data__follow["module follow"]
  crate__ikarita_reader_php__request__data__laravel["module laravel"]:::this
  crate__ikarita_reader_php__request__data__lookup["module lookup"]
  crate__ikarita_reader_php__request__data__names["module names"]
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__request__data__laravel
  crate__ikarita_reader_php__request__data__laravel -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__data__laravel -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__data__laravel -.-> crate__ikarita_reader_php__request__data__names
  crate__ikarita_reader_php__request__data__lookup -.-> crate__ikarita_reader_php__request__data__laravel
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__ikarita_reader_php__request__data__laravel ["module laravel"]
    crate__ikarita_reader_php__request__data__laravel__calls["module calls"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::request::data::laravel::calls`](laravel/calls.md) · The names of the calls of Laravel that read a table, write it, or name a relation (35a). · uses 0, used by 0
