---
type: Part
title: "module ikarita-reader-php::used"
description: "Finds the packages that one PHP file uses: by the namespace of a class, a function that opens a database, or a PDO address."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::used`

# module `ikarita-reader-php::used`

- Kind: module
- Code: [`crates/reader-php/src/used.rs`](../../../../crates/reader-php/src/used.rs)

## What it does

> Finds the packages that one PHP file uses: by the namespace of a class, a function that opens a database, or a PDO address. An error or a type of a database library is no use of the database.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit a90815d. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/used.rs:3`](../../../../crates/reader-php/src/used.rs#L3)
- [module `ikarita-reader-php::composer`](composer.md) · approximate · `use` line · [`crates/reader-php/src/used.rs:5`](../../../../crates/reader-php/src/used.rs#L5)
- [module `ikarita-reader-php::engine`](engine.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/used.rs:6`](../../../../crates/reader-php/src/used.rs#L6)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line · [`crates/reader-php/src/used.rs:7`](../../../../crates/reader-php/src/used.rs#L7)
- [module `ikarita-reader-php::services`](services.md) · approximate · `use` line · [`crates/reader-php/src/used.rs:8`](../../../../crates/reader-php/src/used.rs#L8)

Indirect: 21 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::only_types`](only_types.md) · approximate · `use` line · [`crates/reader-php/src/only_types.rs:5`](../../../../crates/reader-php/src/only_types.rs#L5)
- [module `ikarita-reader-php::services`](services.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/services.rs:18`](../../../../crates/reader-php/src/services.rs#L18)

Indirect: 25 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__composer["module composer"]
  crate__ikarita_reader_php__engine["module engine"]
  crate__ikarita_reader_php__only_Utypes["module only_types"]
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__services["module services"]
  crate__ikarita_reader_php__used["module used"]:::this
  crate__ikarita_reader_php__only_Utypes -.-> crate__ikarita_reader_php__used
  crate__ikarita_reader_php__services -.-> crate__ikarita_reader_php__used
  crate__ikarita_reader_php__used -.-> crate__ikarita_model
  crate__ikarita_reader_php__used -.-> crate__ikarita_reader_php__composer
  crate__ikarita_reader_php__used -.-> crate__ikarita_reader_php__engine
  crate__ikarita_reader_php__used -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__used -.-> crate__ikarita_reader_php__services
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
