---
type: Part
title: "module ikarita-reader-php::request::objects"
description: "Knows the class behind each property, table and component of a CakePHP or Laravel class, and which method a call of it runs."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::objects`

# module `ikarita-reader-php::request::objects`

- Kind: module
- Code: [`crates/reader-php/src/request/objects.rs`](../../../../../crates/reader-php/src/request/objects.rs)

## What it does

The description file:

> Knows the class behind each property, table and component of a CakePHP or Laravel class, and which method a call of it runs.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 31f88ba.

The doc comment:

> The class of each object that a method uses, so that a step goes to the method that the code calls and not to all methods of the next class (33b, "Release C").

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/objects.rs:5`](../../../../../crates/reader-php/src/request/objects.rs#L5)
- [module `ikarita-reader-php::cake`](../cake.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/objects.rs:9`](../../../../../crates/reader-php/src/request/objects.rs#L9)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/objects.rs:10`](../../../../../crates/reader-php/src/request/objects.rs#L10)
- [module `ikarita-reader-php::request::stations`](stations.md) · approximate · `use` line · [`crates/reader-php/src/request/objects.rs:7`](../../../../../crates/reader-php/src/request/objects.rs#L7)
- [module `ikarita-reader-php::request::steps`](steps.md) · approximate · `use` line · [`crates/reader-php/src/request/objects.rs:8`](../../../../../crates/reader-php/src/request/objects.rs#L8)

Indirect: 17 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__cake["module cake"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__objects["module objects"]:::this
  crate__ikarita_reader_php__request__stations["module stations"]
  crate__ikarita_reader_php__request__steps["module steps"]
  crate__ikarita_reader_php__request__objects -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__objects -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__request__objects -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__objects -.-> crate__ikarita_reader_php__request__stations
  crate__ikarita_reader_php__request__objects -.-> crate__ikarita_reader_php__request__steps
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
