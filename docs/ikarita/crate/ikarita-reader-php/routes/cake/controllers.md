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

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 61079ff.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::child`](../../child.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/controllers.rs:1`](../../../../../../crates/reader-php/src/routes/cake/controllers.rs#L1)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/controllers.rs:2`](../../../../../../crates/reader-php/src/routes/cake/controllers.rs#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__cake__controllers["module controllers"]:::this
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__routes__cake__controllers -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
