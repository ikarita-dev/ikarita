---
type: Part
title: "module ikarita-reader-php::routes::laravel::registrar"
description: "Reads the calls of the class Route of Laravel: groups, verbs, and routes with no controller."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::laravel`](../laravel.md) › module `ikarita-reader-php::routes::laravel::registrar`

# module `ikarita-reader-php::routes::laravel::registrar`

- Kind: module
- Code: [`crates/reader-php/src/routes/laravel/registrar.rs`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs)

## What it does

> Reads the calls of the class Route of Laravel: groups, verbs, and routes with no controller.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 5cf9771. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/laravel/registrar.rs:1`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L1)
- [module `ikarita-reader-php::entries`](../../entries.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel/registrar.rs:6`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L6)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/laravel/registrar.rs:7`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L7)
- [module `ikarita-reader-php::routes::laravel::resources`](resources.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/laravel/registrar.rs:5`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L5)
- [module `ikarita-reader-php::routes::laravel::scope`](scope.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel/registrar.rs:4`](../../../../../../crates/reader-php/src/routes/laravel/registrar.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__entries["module entries"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__laravel__registrar["module registrar"]:::this
  crate__ikarita_reader_php__routes__laravel__resources["module resources"]
  crate__ikarita_reader_php__routes__laravel__scope["module scope"]
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__routes__laravel__resources
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__routes__laravel__scope
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
