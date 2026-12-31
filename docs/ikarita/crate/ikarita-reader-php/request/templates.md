---
type: Part
title: "module ikarita-reader-php::request::templates"
description: "Reads which templates and which files for the browser one template of CakePHP or Blade names."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::templates`

# module `ikarita-reader-php::request::templates`

- Kind: module
- Code: [`crates/reader-php/src/request/templates.rs`](../../../../../crates/reader-php/src/request/templates.rs)

## What it does

> Reads which templates and which files for the browser one template of CakePHP or Blade names.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit f5d29a1. The code changed after this text.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/templates.rs:2`](../../../../../crates/reader-php/src/request/templates.rs#L2)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line · [`crates/reader-php/src/request/templates.rs:3`](../../../../../crates/reader-php/src/request/templates.rs#L3)
- [module `ikarita-reader-php::request::livewire`](livewire.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/templates.rs:1`](../../../../../crates/reader-php/src/request/templates.rs#L1)

Indirect: 20 more parts, through the parts above.

## Used by

- [module `ikarita-reader-php::request::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/lines.rs:13`](../../../../../crates/reader-php/src/request/lines.rs#L13)
- [module `ikarita-reader-php::request::shown`](shown.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/shown.rs:8`](../../../../../crates/reader-php/src/request/shown.rs#L8)

Indirect: 7 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__apps["module apps"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__request__lines["module lines"]
  crate__ikarita_reader_php__request__livewire["module livewire"]
  crate__ikarita_reader_php__request__shown["module shown"]
  crate__ikarita_reader_php__request__templates["module templates"]:::this
  crate__ikarita_reader_php__request__lines -.-> crate__ikarita_reader_php__request__templates
  crate__ikarita_reader_php__request__shown -.-> crate__ikarita_reader_php__request__templates
  crate__ikarita_reader_php__request__templates -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__request__templates -.-> crate__ikarita_reader_php__paths
  crate__ikarita_reader_php__request__templates -.-> crate__ikarita_reader_php__request__livewire
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
