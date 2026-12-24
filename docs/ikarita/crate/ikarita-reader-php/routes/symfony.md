---
type: Part
title: "module ikarita-reader-php::routes::symfony"
description: "Finds the routes of a Symfony app: its route files in YAML and PHP, and the folders whose controllers they load."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../routes.md) › module `ikarita-reader-php::routes::symfony`

# module `ikarita-reader-php::routes::symfony`

- Kind: module
- Code: [`crates/reader-php/src/routes/symfony.rs`](../../../../../crates/reader-php/src/routes/symfony.rs)

## What it does

> Finds the routes of a Symfony app: its route files in YAML and PHP, and the folders whose controllers they load.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit b2d7cb5. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../../ikarita-jsonc.md) · approximate · 2 relations of parts inside · [`crates/reader-php/src/routes/symfony.rs:3`](../../../../../crates/reader-php/src/routes/symfony.rs#L3)
- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/routes/symfony.rs:4`](../../../../../crates/reader-php/src/routes/symfony.rs#L4)
- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/symfony.rs:7`](../../../../../crates/reader-php/src/routes/symfony.rs#L7)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line · [`crates/reader-php/src/routes/symfony.rs:8`](../../../../../crates/reader-php/src/routes/symfony.rs#L8)
- [module `ikarita-reader-php::entries`](../entries.md) · approximate · `use` line, and 2 relations of parts inside · [`crates/reader-php/src/routes/symfony.rs:9`](../../../../../crates/reader-php/src/routes/symfony.rs#L9)
- [module `ikarita-reader-php::parse`](../parse.md) · approximate · `use` line, path in the code, and 2 relations of parts inside · [`crates/reader-php/src/routes/symfony.rs:10`](../../../../../crates/reader-php/src/routes/symfony.rs#L10)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/reader-php/src/routes/symfony.rs:11`](../../../../../crates/reader-php/src/routes/symfony.rs#L11)

## Used by

- [module `ikarita-reader-php::entry_points`](../entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:18`](../../../../../crates/reader-php/src/entry_points.rs#L18)

## Neighbours

This part has too many neighbours for a picture on this page. Run `ikarita open` to see them in the interactive page.

## Inside

This part has 2 parts inside, 5 related parts outside and 9 relations.

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__entries["module entries"]:::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  subgraph crate__ikarita_reader_php__routes__symfony ["module symfony"]
    crate__ikarita_reader_php__routes__symfony__attributes["module attributes"]
    crate__ikarita_reader_php__routes__symfony__config["module config"]
  end
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__routes__symfony__attributes -.-> crate__ikarita_reader_php__routes__symfony__config
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_jsonc
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__symfony__config -.-> crate__ikarita_reader_php__parse
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-php::routes::symfony::attributes`](symfony/attributes.md) · Reads the Route attributes of the controllers of a Symfony app, with the prefix of the class and of the configuration. · uses 5, used by 0

### Row 2

- [module `ikarita-reader-php::routes::symfony::config`](symfony/config.md) · Reads one route file of Symfony, in YAML or in PHP: each route, and each resource with its prefix. · uses 4, used by 1
