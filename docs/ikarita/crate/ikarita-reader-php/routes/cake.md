---
type: Part
title: "module ikarita-reader-php::routes::cake"
description: "Finds the routes of a CakePHP app and of its plugins: the calls of the route builder, and the fallbacks for each action."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../routes.md) › module `ikarita-reader-php::routes::cake`

# module `ikarita-reader-php::routes::cake`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake.rs`](../../../../../crates/reader-php/src/routes/cake.rs)

## What it does

> Finds the routes of a CakePHP app and of its plugins: the calls of the route builder, and the fallbacks for each action.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit e0f4249.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:1`](../../../../../crates/reader-php/src/routes/cake.rs#L1)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:2`](../../../../../crates/reader-php/src/routes/cake.rs#L2)
- [module `ikarita-reader-php::cake`](../cake.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:5`](../../../../../crates/reader-php/src/routes/cake.rs#L5)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes/cake.rs:6`](../../../../../crates/reader-php/src/routes/cake.rs#L6)
- [module `ikarita-reader-php::entries`](../entries.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake.rs:7`](../../../../../crates/reader-php/src/routes/cake.rs#L7)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:8`](../../../../../crates/reader-php/src/routes/cake.rs#L8)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake.rs:9`](../../../../../crates/reader-php/src/routes/cake.rs#L9)
- [module `ikarita-reader-php::run`](../run.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake.rs:10`](../../../../../crates/reader-php/src/routes/cake.rs#L10)

## Used by

- [module `ikarita-reader-php::entry_points`](../entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:17`](../../../../../crates/reader-php/src/entry_points.rs#L17)
- [module `ikarita-reader-php::views`](../views.md) · approximate · `use` line · [`crates/reader-php/src/views.rs:9`](../../../../../crates/reader-php/src/views.rs#L9)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 3 parts inside, 4 related parts outside and 8 relations.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__cake["module cake"]:::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  subgraph crate__ikarita_reader_php__routes__cake ["module cake"]
    crate__ikarita_reader_php__routes__cake__controllers["module controllers"]
    crate__ikarita_reader_php__routes__cake__resources["module resources"]
    crate__ikarita_reader_php__routes__cake__scope["module scope"]
  end
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__cake__resources -.-> crate__ikarita_reader_php__routes__cake__scope
  crate__ikarita_reader_php__routes__cake__scope -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__routes__cake__scope -.-> crate__ikarita_reader_php__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::routes::cake::controllers`](cake/controllers.md) · Lists the controllers of a CakePHP app with the actions that a fallback route can reach. · uses 2, used by 0
- [module `ikarita-reader-php::routes::cake::resources`](cake/resources.md) · Gives the routes of a resource of CakePHP, with its options and the routes inside one item. · uses 4, used by 0

### Row 2

- [module `ikarita-reader-php::routes::cake::scope`](cake/scope.md) · Holds what the scopes, prefixes and plugins around a route of CakePHP give it, and how its route class writes a name. · uses 2, used by 1
