---
type: Part
title: "module ikarita-reader-php::request::data::here"
description: "The method that the reader follows now, and what it finds there: tables, steps and queries with no name (35a)."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::here`

# module `ikarita-reader-php::request::data::here`

- Kind: module
- Code: [`crates/reader-php/src/request/data/here.rs`](../../../../../../crates/reader-php/src/request/data/here.rs)

## What it does

> The method that the reader follows now, and what it finds there: tables, steps and queries with no name (35a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/here.rs:5`](../../../../../../crates/reader-php/src/request/data/here.rs#L5)
- [module `ikarita-reader-php::request::steps`](../steps.md) · approximate · `use` line · [`crates/reader-php/src/request/data/here.rs:7`](../../../../../../crates/reader-php/src/request/data/here.rs#L7)

## Used by

- [module `ikarita-reader-php::request::data::follow`](follow.md) · approximate · `use` line · [`crates/reader-php/src/request/data/follow.rs:3`](../../../../../../crates/reader-php/src/request/data/follow.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__request__data__follow["module follow"]
  crate__ikarita_reader_php__request__data__here["module here"]:::this
  crate__ikarita_reader_php__request__steps["module steps"]:::outside
  crate__ikarita_reader_php__request__data__follow -.-> crate__ikarita_reader_php__request__data__here
  crate__ikarita_reader_php__request__data__here -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__data__here -.-> crate__ikarita_reader_php__request__steps
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
