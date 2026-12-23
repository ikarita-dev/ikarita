---
type: Part
title: "module ikarita-reader-php::routes::laravel::resources"
description: "Gives the routes of a resource of Laravel, with its options, its parents and the name of its parameter."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::laravel`](../laravel.md) › module `ikarita-reader-php::routes::laravel::resources`

# module `ikarita-reader-php::routes::laravel::resources`

- Kind: module
- Code: [`crates/reader-php/src/routes/laravel/resources.rs`](../../../../../../crates/reader-php/src/routes/laravel/resources.rs)

## What it does

> Gives the routes of a resource of Laravel, with its options, its parents and the name of its parameter.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 5cf9771.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel/resources.rs:1`](../../../../../../crates/reader-php/src/routes/laravel/resources.rs#L1)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/laravel/resources.rs:5`](../../../../../../crates/reader-php/src/routes/laravel/resources.rs#L5)
- [module `ikarita-reader-php::routes::laravel::scope`](scope.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel/resources.rs:3`](../../../../../../crates/reader-php/src/routes/laravel/resources.rs#L3)

## Used by

- [module `ikarita-reader-php::routes::laravel::registrar`](registrar.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/laravel/registrar.rs:5`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__laravel__registrar["module registrar"]
  crate__ikarita_reader_php__routes__laravel__resources["module resources"]:::this
  crate__ikarita_reader_php__routes__laravel__scope["module scope"]
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__routes__laravel__resources
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_reader_php__routes__laravel__scope
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
