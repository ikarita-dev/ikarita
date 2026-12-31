---
type: Part
title: "module ikarita-reader-php::only_types"
description: "The files of CakePHP and of Laravel that only name a type of the database code (33i): an entity, a rule, the type of a query or of a model."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::only_types`

# module `ikarita-reader-php::only_types`

- Kind: module
- Code: [`crates/reader-php/src/only_types.rs`](../../../../crates/reader-php/src/only_types.rs)

## What it does

> The files of CakePHP and of Laravel that only name a type of the database
> code (33i): an entity, a rule, the type of a query or of a model. Such a
> file asks no table.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/only_types.rs:5`](../../../../crates/reader-php/src/only_types.rs#L5)
- [module `ikarita-reader-php::used`](used.md) · approximate · `use` line · [`crates/reader-php/src/only_types.rs:6`](../../../../crates/reader-php/src/only_types.rs#L6)

Indirect: 24 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::services`](services.md) · approximate · `use` line · [`crates/reader-php/src/services.rs:14`](../../../../crates/reader-php/src/services.rs#L14)

Indirect: 26 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__only_Utypes["module only_types"]:::this
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__services["module services"]
  crate__ikarita_reader_php__used["module used"]
  crate__ikarita_reader_php__only_Utypes -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__only_Utypes -.-> crate__ikarita_reader_php__used
  crate__ikarita_reader_php__services -.-> crate__ikarita_reader_php__only_Utypes
  classDef this stroke-width:3px
```
