---
type: Part
title: "module ikarita-reader-php::routes::symfony::attributes"
description: "Reads the Route attributes of the controllers of a Symfony app, with the prefix of the class and of the configuration."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::symfony`](../symfony.md) › module `ikarita-reader-php::routes::symfony::attributes`

# module `ikarita-reader-php::routes::symfony::attributes`

- Kind: module
- Code: [`crates/reader-php/src/routes/symfony/attributes.rs`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs)

## What it does

> Reads the Route attributes of the controllers of a Symfony app, with the prefix of the class and of the configuration.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit b2d7cb5.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/symfony/attributes.rs:1`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs#L1)
- [module `ikarita-reader-php::entries`](../../entries.md) · approximate · `use` line · [`crates/reader-php/src/routes/symfony/attributes.rs:5`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs#L5)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/symfony/attributes.rs:6`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs#L6)
- [module `ikarita-reader-php::paths`](../../paths.md) · approximate · `use` line · [`crates/reader-php/src/routes/symfony/attributes.rs:7`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs#L7)
- [module `ikarita-reader-php::routes::symfony::config`](config.md) · approximate · `use` line · [`crates/reader-php/src/routes/symfony/attributes.rs:3`](../../../../../../crates/reader-php/src/routes/symfony/attributes.rs#L3)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__entries["module entries"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__routes__symfony__attributes["module attributes"]:::this
  crate__ikarita_reader_php__routes__symfony__config["module config"]
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__routes__symfony__config
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
