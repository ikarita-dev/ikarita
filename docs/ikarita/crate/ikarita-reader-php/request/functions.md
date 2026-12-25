---
type: Part
title: "module ikarita-reader-php::request::functions"
description: "The methods and the functions of the code, with their lines and with the name that a person knows (35a)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::functions`

# module `ikarita-reader-php::request::functions`

- Kind: module
- Code: [`crates/reader-php/src/request/functions.rs`](../../../../../crates/reader-php/src/request/functions.rs)

## What it does

> The methods and the functions of the code, with their lines and with the name that a person knows (35a).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/functions.rs:5`](../../../../../crates/reader-php/src/request/functions.rs#L5)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line · [`crates/reader-php/src/request/functions.rs:7`](../../../../../crates/reader-php/src/request/functions.rs#L7)

## Used by

- [module `ikarita-reader-php::request::steps`](steps.md) · approximate · `use` line · [`crates/reader-php/src/request/steps.rs:10`](../../../../../crates/reader-php/src/request/steps.rs#L10)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__functions["module functions"]:::this
  crate__ikarita_reader_php__request__steps["module steps"]
  crate__ikarita_reader_php__request__functions -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__functions -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__steps -.-> crate__ikarita_reader_php__request__functions
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
