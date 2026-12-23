---
type: Part
title: "module ikarita-reader-php::routes::laravel::scope"
description: "Holds what the groups around a route of Laravel give it: the prefix, the namespace and the controller."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::laravel`](../laravel.md) › module `ikarita-reader-php::routes::laravel::scope`

# module `ikarita-reader-php::routes::laravel::scope`

- Kind: module
- Code: [`crates/reader-php/src/routes/laravel/scope.rs`](../../../../../../crates/reader-php/src/routes/laravel/scope.rs)

## What it does

> Holds what the groups around a route of Laravel give it: the prefix, the namespace and the controller.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 5cf9771.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/laravel/scope.rs:2`](../../../../../../crates/reader-php/src/routes/laravel/scope.rs#L2)

## Used by

- [module `ikarita-reader-php::routes::laravel::registrar`](registrar.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel/registrar.rs:4`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L4)
- [module `ikarita-reader-php::routes::laravel::resources`](resources.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel/resources.rs:3`](../../../../../../crates/reader-php/src/routes/laravel/resources.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__laravel__registrar["module registrar"]
  crate__ikarita_reader_php__routes__laravel__resources["module resources"]
  crate__ikarita_reader_php__routes__laravel__scope["module scope"]:::this
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__routes__laravel__scope
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_reader_php__routes__laravel__scope
  crate__ikarita_reader_php__routes__laravel__scope -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
