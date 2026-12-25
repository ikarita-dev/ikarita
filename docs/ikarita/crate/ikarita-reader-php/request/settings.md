---
type: Part
title: "module ikarita-reader-php::request::settings"
description: "Finds the file that gives each setting and each constant of a CakePHP app or a Laravel app."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::settings`

# module `ikarita-reader-php::request::settings`

- Kind: module
- Code: [`crates/reader-php/src/request/settings.rs`](../../../../../crates/reader-php/src/request/settings.rs)

## What it does

> Finds the file that gives each setting and each constant of a CakePHP app or a Laravel app. It never keeps a value.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f5d29a1. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/settings.rs:3`](../../../../../crates/reader-php/src/request/settings.rs#L3)
- [module `ikarita-reader-php::child`](../child.md) · approximate · `use` line · [`crates/reader-php/src/request/settings.rs:4`](../../../../../crates/reader-php/src/request/settings.rs#L4)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line · [`crates/reader-php/src/request/settings.rs:5`](../../../../../crates/reader-php/src/request/settings.rs#L5)

## Used by

- [module `ikarita-reader-php::request::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/lines.rs:10`](../../../../../crates/reader-php/src/request/lines.rs#L10)
- [module `ikarita-reader-php::request::steps`](steps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/steps.rs:10`](../../../../../crates/reader-php/src/request/steps.rs#L10)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__apps["module apps"]:::outside
  crate__ikarita_reader_php__child["module child"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__request__lines["module lines"]
  crate__ikarita_reader_php__request__settings["module settings"]:::this
  crate__ikarita_reader_php__request__steps["module steps"]
  crate__ikarita_reader_php__request__lines -.-> crate__ikarita_reader_php__request__settings
  crate__ikarita_reader_php__request__settings -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__request__settings -.-> crate__ikarita_reader_php__child
  crate__ikarita_reader_php__request__settings -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__request__steps -.-> crate__ikarita_reader_php__request__settings
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
