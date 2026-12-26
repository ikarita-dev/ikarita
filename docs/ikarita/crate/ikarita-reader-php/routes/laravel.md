---
type: Part
title: "module ikarita-reader-php::routes::laravel"
description: "Finds the routes of a Laravel app: it follows the route files that the bootstrap file and the providers load."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../routes.md) › module `ikarita-reader-php::routes::laravel`

# module `ikarita-reader-php::routes::laravel`

- Kind: module
- Code: [`crates/reader-php/src/routes/laravel.rs`](../../../../../crates/reader-php/src/routes/laravel.rs)

## What it does

> Finds the routes of a Laravel app: it follows the route files that the bootstrap file and the providers load.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 41f3510. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/laravel.rs:3`](../../../../../crates/reader-php/src/routes/laravel.rs#L3)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/routes/laravel.rs:4`](../../../../../crates/reader-php/src/routes/laravel.rs#L4)
- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel.rs:7`](../../../../../crates/reader-php/src/routes/laravel.rs#L7)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel.rs:8`](../../../../../crates/reader-php/src/routes/laravel.rs#L8)
- [module `ikarita-reader-php::entries`](../entries.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes/laravel.rs:9`](../../../../../crates/reader-php/src/routes/laravel.rs#L9)
- [module `ikarita-reader-php::jobs`](../jobs.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/laravel.rs:10`](../../../../../crates/reader-php/src/routes/laravel.rs#L10)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-php/src/routes/laravel.rs:11`](../../../../../crates/reader-php/src/routes/laravel.rs#L11)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line · [`crates/reader-php/src/routes/laravel.rs:12`](../../../../../crates/reader-php/src/routes/laravel.rs#L12)

## Used by

- [module `ikarita-reader-php::entry_points`](../entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:21`](../../../../../crates/reader-php/src/entry_points.rs#L21)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 3 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__entries["module entries"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_php__routes__laravel ["module laravel"]
    crate__ikarita_reader_php__routes__laravel__registrar["module registrar"]
    crate__ikarita_reader_php__routes__laravel__resources["module resources"]
    crate__ikarita_reader_php__routes__laravel__scope["module scope"]
  end
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__routes__laravel__resources
  crate__ikarita_reader_php__routes__laravel__registrar -.-> crate__ikarita_reader_php__routes__laravel__scope
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__laravel__resources -.-> crate__ikarita_reader_php__routes__laravel__scope
  crate__ikarita_reader_php__routes__laravel__scope -.-> crate__ikarita_reader_php__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::routes::laravel::registrar`](laravel/registrar.md) · Reads the calls of the class Route of Laravel: groups, verbs, and routes with no controller. · uses 5, used by 0

### Row 2

- [module `ikarita-reader-php::routes::laravel::resources`](laravel/resources.md) · Gives the routes of a resource of Laravel, with its options, its parents and the name of its parameter. · uses 3, used by 1
- [module `ikarita-reader-php::routes::laravel::scope`](laravel/scope.md) · Holds what the groups around a route of Laravel give it: the prefix, the namespace and the controller. · uses 1, used by 2
