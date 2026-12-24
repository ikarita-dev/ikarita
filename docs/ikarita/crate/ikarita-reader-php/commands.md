---
type: Part
title: "module ikarita-reader-php::commands"
description: "Finds the commands of a PHP app and their names: a signature of Laravel, an attribute of Symfony, or a command class of CakePHP."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-reader-php`](../ikarita-reader-php.md) › module `ikarita-reader-php::commands`

# module `ikarita-reader-php::commands`

- Kind: module
- Code: [`crates/reader-php/src/commands.rs`](../../../../crates/reader-php/src/commands.rs)

## What it does

> Finds the commands of a PHP app and their names: a signature of Laravel, an attribute of Symfony, or a command class of CakePHP.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 0a6dede.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::cake`](cake.md) · approximate · `use` line · [`crates/reader-php/src/commands.rs:3`](../../../../crates/reader-php/src/commands.rs#L3)
- [module `ikarita-reader-php::parse`](parse.md) · approximate · `use` line · [`crates/reader-php/src/commands.rs:4`](../../../../crates/reader-php/src/commands.rs#L4)
- [module `ikarita-reader-php::paths`](paths.md) · approximate · `use` line · [`crates/reader-php/src/commands.rs:5`](../../../../crates/reader-php/src/commands.rs#L5)
- [module `ikarita-reader-php::views`](views.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/commands.rs:6`](../../../../crates/reader-php/src/commands.rs#L6)

Indirect: 23 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::entry_points`](entry_points.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/entry_points.rs:12`](../../../../crates/reader-php/src/entry_points.rs#L12)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__cake["module cake"]
  crate__ikarita_reader_php__commands["module commands"]:::this
  crate__ikarita_reader_php__entry_Upoints["module entry_points"]
  crate__ikarita_reader_php__parse["module parse"]
  crate__ikarita_reader_php__paths["module paths"]
  crate__ikarita_reader_php__views["module views"]
  crate__ikarita_reader_php__commands -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__commands -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__commands -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__commands -.-> crate__ikarita_reader_php__views
  crate__ikarita_reader_php__entry_Upoints -.-> crate__ikarita_reader_php__commands
  classDef this stroke-width:3px
```
