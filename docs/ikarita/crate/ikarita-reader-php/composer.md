---
type: Part
title: "module ikarita-reader-php::composer"
description: "Reads a composer.json: the name, the description, the packages, and the autoload map that says in which file each class is."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::composer`

# module `ikarita-reader-php::composer`

- Kind: module
- Code: [`crates/reader-php/src/composer.rs`](../../../../crates/reader-php/src/composer.rs)

## What it does

> Reads a composer.json: the name, the description, the packages, and the autoload map that says in which file each class is.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f30c41b.

## Entry points and pages

None.

## Uses

- [crate `ikarita-jsonc`](../ikarita-jsonc.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/composer.rs:1`](../../../../crates/reader-php/src/composer.rs#L1)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/composer.rs:3`](../../../../crates/reader-php/src/composer.rs#L3)

Indirect: 1 more part, through the parts above.

## Used by

- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/apps.rs:6`](../../../../crates/reader-php/src/apps.rs#L6)
- [module `ikarita-reader-php::describe`](describe.md) · approximate · `use` line · [`crates/reader-php/src/describe.rs:3`](../../../../crates/reader-php/src/describe.rs#L3)
- [module `ikarita-reader-php::index`](~69ndex.md) · approximate · `use` line · [`crates/reader-php/src/index.rs:3`](../../../../crates/reader-php/src/index.rs#L3)
- [module `ikarita-reader-php::used`](used.md) · approximate · `use` line · [`crates/reader-php/src/used.rs:5`](../../../../crates/reader-php/src/used.rs#L5)

Indirect: 22 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_jsonc("crate ikarita-jsonc · library"):::outside
  crate__ikarita_reader_php__apps["module apps"]
  crate__ikarita_reader_php__composer["module composer"]:::this
  crate__ikarita_reader_php__describe["module describe"]
  crate__ikarita_reader_php___T69ndex["module index"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__used["module used"]
  crate__ikarita_reader_php__apps -.-> crate__ikarita_reader_php__composer
  crate__ikarita_reader_php__composer -.-> crate__ikarita_jsonc
  crate__ikarita_reader_php__composer -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__describe -.-> crate__ikarita_reader_php__composer
  crate__ikarita_reader_php___T69ndex -.-> crate__ikarita_reader_php__composer
  crate__ikarita_reader_php__used -.-> crate__ikarita_reader_php__composer
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
