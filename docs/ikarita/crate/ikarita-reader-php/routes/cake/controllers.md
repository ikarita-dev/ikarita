---
type: Part
title: "module ikarita-reader-php::routes::cake::controllers"
description: "Lists the controllers of a CakePHP app with the actions that a fallback route can reach."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::controllers`

# module `ikarita-reader-php::routes::cake::controllers`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/controllers.rs`](../../../../../../crates/reader-php/src/routes/cake/controllers.rs)

## What it does

> Lists the controllers of a CakePHP app with the actions that a fallback route can reach.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 61079ff. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::child`](../../child.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/controllers.rs:3`](../../../../../../crates/reader-php/src/routes/cake/controllers.rs#L3)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/controllers.rs:4`](../../../../../../crates/reader-php/src/routes/cake/controllers.rs#L4)
- [module `ikarita-reader-php::paths`](../../paths.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/controllers.rs:5`](../../../../../../crates/reader-php/src/routes/cake/controllers.rs#L5)

## Used by

- [module `ikarita-reader-php::routes::cake::expand`](expand.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/expand.rs:5`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L5)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__routes__cake__controllers["module controllers"]:::this
  crate__ikarita_reader_php__routes__cake__expand["module expand"]
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_reader_php__routes__cake__controllers
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
