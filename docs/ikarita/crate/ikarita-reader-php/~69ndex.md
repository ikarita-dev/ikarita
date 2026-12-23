---
type: Part
title: "module ikarita-reader-php::index"
description: "Finds the file of a PHP class or function by its name, in the order in which Composer looks."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::index`

# module `ikarita-reader-php::index`

- Kind: module
- Code: [`crates/reader-php/src/index.rs`](../../../../crates/reader-php/src/index.rs)

## What it does

> Finds the file of a PHP class or function by its name, in the order in which Composer looks.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit c9f513f.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::composer`](composer.md) · approximate · `use` line · [`crates/reader-php/src/index.rs:3`](../../../../crates/reader-php/src/index.rs#L3)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/index.rs:4`](../../../../crates/reader-php/src/index.rs#L4)
- [module `ikarita-reader-php::run`](run.md) · approximate · `use` line · [`crates/reader-php/src/index.rs:5`](../../../../crates/reader-php/src/index.rs#L5)

Indirect: 13 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:10`](../../../../crates/reader-php/src/entry_points.rs#L10)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/lines.rs:9`](../../../../crates/reader-php/src/lines.rs#L9)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__composer["module composer"]
  crate__ikarita_reader_php__entry_Upoints["module entry_points"]
  crate__ikarita_reader_php___T69ndex["module index"]:::this
  crate__ikarita_reader_php__lines["module lines"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__run["module run"]
  crate__ikarita_reader_php__entry_Upoints -.-> crate__ikarita_reader_php___T69ndex
  crate__ikarita_reader_php___T69ndex -.-> crate__ikarita_reader_php__composer
  crate__ikarita_reader_php___T69ndex -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php___T69ndex -.-> crate__ikarita_reader_php__run
  crate__ikarita_reader_php__lines -.-> crate__ikarita_reader_php___T69ndex
  classDef this stroke-width:3px
```
