---
type: Part
title: "module ikarita-reader-php::routes::cake::scope"
description: "Holds what the scopes, prefixes and plugins around a route of CakePHP give it, and how its route class writes a name."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::scope`

# module `ikarita-reader-php::routes::cake::scope`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/scope.rs`](../../../../../../crates/reader-php/src/routes/cake/scope.rs)

## What it does

> Holds what the scopes, prefixes and plugins around a route of CakePHP give it, and how its route class writes a name.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 61079ff. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::cake`](../../cake.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/scope.rs:1`](../../../../../../crates/reader-php/src/routes/cake/scope.rs#L1)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/scope.rs:2`](../../../../../../crates/reader-php/src/routes/cake/scope.rs#L2)

## Used by

- [module `ikarita-reader-php::routes::cake::connect`](connect.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/connect.rs:5`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L5)
- [module `ikarita-reader-php::routes::cake::resources`](resources.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/resources.rs:5`](../../../../../../crates/reader-php/src/routes/cake/resources.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__cake["module cake"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__cake__connect["module connect"]
  crate__ikarita_reader_php__routes__cake__resources["module resources"]
  crate__ikarita_reader_php__routes__cake__scope["module scope"]:::this
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__routes__cake__scope
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__routes__cake__scope
  crate__ikarita_reader_php__routes__cake__scope -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__routes__cake__scope -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
