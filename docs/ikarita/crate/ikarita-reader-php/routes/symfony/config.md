---
type: Part
title: "module ikarita-reader-php::routes::symfony::config"
description: "Reads one route file of Symfony, in YAML or in PHP: each route, and each resource with its prefix."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::symfony`](../symfony.md) › module `ikarita-reader-php::routes::symfony::config`

# module `ikarita-reader-php::routes::symfony::config`

- Kind: module
- Code: [`crates/reader-php/src/routes/symfony/config.rs`](../../../../../../crates/reader-php/src/routes/symfony/config.rs)

## What it does

> Reads one route file of Symfony, in YAML or in PHP: each route, and each resource with its prefix.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit b2d7cb5.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../../../ikarita-jsonc.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/routes/symfony/config.rs:1`](../../../../../../crates/reader-php/src/routes/symfony/config.rs#L1)
- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/symfony/config.rs:2`](../../../../../../crates/reader-php/src/routes/symfony/config.rs#L2)
- [module `ikarita-reader-php::entries`](../../entries.md) · approximate · `use` line · [`crates/reader-php/src/routes/symfony/config.rs:5`](../../../../../../crates/reader-php/src/routes/symfony/config.rs#L5)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/symfony/config.rs:6`](../../../../../../crates/reader-php/src/routes/symfony/config.rs#L6)

## Used by

- [module `ikarita-reader-php::routes::symfony::attributes`](attributes.md) · approximate · `use` line · [`crates/reader-php/src/routes/symfony/attributes.rs:3`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__entries["module entries"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__symfony__attributes["module attributes"]
  crate__ikarita_reader_php__routes__symfony__config["module config"]:::this
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__routes__symfony__config
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_jsonc
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
