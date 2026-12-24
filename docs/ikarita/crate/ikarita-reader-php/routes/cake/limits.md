---
type: Part
title: "module ikarita-reader-php::routes::cake::limits"
description: "Reads what the options of a CakePHP route let it answer: the patterns of its keys, its host and its list of controllers or actions."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::limits`

# module `ikarita-reader-php::routes::cake::limits`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/limits.rs`](../../../../../../crates/reader-php/src/routes/cake/limits.rs)

## What it does

> Reads what the options of a CakePHP route let it answer: the patterns of its keys, its host and its list of controllers or actions. A route with a limit hides no other route.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4e6b92e.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/limits.rs:1`](../../../../../../crates/reader-php/src/routes/cake/limits.rs#L1)

## Used by

- [module `ikarita-reader-php::routes::cake::connect`](connect.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/connect.rs:4`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L4)
- [module `ikarita-reader-php::routes::cake::resources`](resources.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/resources.rs:4`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L4)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__cake__connect["module connect"]
  crate__ikarita_reader_php__routes__cake__limits["module limits"]:::this
  crate__ikarita_reader_php__routes__cake__resources["module resources"]
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__routes__cake__limits
  crate__ikarita_reader_php__routes__cake__limits -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__routes__cake__limits
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
