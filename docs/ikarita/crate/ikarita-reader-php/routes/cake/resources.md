---
type: Part
title: "module ikarita-reader-php::routes::cake::resources"
description: "Gives the routes of a resource of CakePHP, with its options and the routes inside one item."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::resources`

# module `ikarita-reader-php::routes::cake::resources`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/resources.rs`](../../../../../../crates/reader-php/src/routes/cake/resources.rs)

## What it does

> Gives the routes of a resource of CakePHP, with its options and the routes inside one item.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 61079ff. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/resources.rs:1`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L1)
- [module `ikarita-reader-php::cake`](../../cake.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/resources.rs:7`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L7)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/resources.rs:8`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L8)
- [module `ikarita-reader-php::routes::cake::limits`](limits.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/resources.rs:4`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L4)
- [module `ikarita-reader-php::routes::cake::scope`](scope.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/resources.rs:5`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L5)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__cake["module cake"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__cake__limits["module limits"]
  crate__ikarita_reader_php__routes__cake__resources["module resources"]:::this
  crate__ikarita_reader_php__routes__cake__scope["module scope"]
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__routes__cake__limits
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__routes__cake__scope
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
