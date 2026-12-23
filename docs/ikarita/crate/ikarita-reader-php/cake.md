---
type: Part
title: "module ikarita-reader-php::cake"
description: "Turns a word such as fetchTable('Orders') into the class that CakePHP finds for it."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::cake`

# module `ikarita-reader-php::cake`

- Kind: module
- Code: [`crates/reader-php/src/cake.rs`](../../../../crates/reader-php/src/cake.rs)

## What it does

> Turns a word such as fetchTable('Orders') into the class that CakePHP finds for it.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 9cd5cf9. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::apps`](apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/cake.rs:1`](../../../../crates/reader-php/src/cake.rs#L1)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/cake.rs:2`](../../../../crates/reader-php/src/cake.rs#L2)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/cake.rs:3`](../../../../crates/reader-php/src/cake.rs#L3)

Indirect: 21 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::commands`](commands.md) · approximate · `use` line · [`crates/reader-php/src/commands.rs:3`](../../../../crates/reader-php/src/commands.rs#L3)
- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line · [`crates/reader-php/src/entry_points.rs:8`](../../../../crates/reader-php/src/entry_points.rs#L8)
- [module `ikarita-reader-php::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/lines.rs:6`](../../../../crates/reader-php/src/lines.rs#L6)
- [module `ikarita-reader-php::routes`](routes.md) · approximate · 3 relations of parts inside · [`crates/reader-php/src/routes/cake.rs:5`](../../../../crates/reader-php/src/routes/cake.rs#L5)
- [module `ikarita-reader-php::views`](views.md) · approximate · `use` line · [`crates/reader-php/src/views.rs:4`](../../../../crates/reader-php/src/views.rs#L4)

Indirect: 19 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__apps["module apps"]
  crate__ikarita_reader_php__cake["module cake"]:::this
  crate__ikarita_reader_php__commands["module commands"]
  crate__ikarita_reader_php__entry_Upoints["module entry_points"]
  crate__ikarita_reader_php__lines["module lines"]
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__routes["module routes"]
  crate__ikarita_reader_php__views["module views"]
  crate__ikarita_reader_php__cake -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__cake -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__cake -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__commands -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__entry_Upoints -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__lines -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__routes -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__views -.-> crate__ikarita_reader_php__cake
  classDef this stroke-width:3px
```
