---
type: Part
title: "module ikarita-reader-php::request::templates"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-php`](../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../request.md) › module `ikarita-reader-php::request::templates`

# module `ikarita-reader-php::request::templates`

- Kind: module
- Code: [`crates/reader-php/src/request/templates.rs`](../../../../../crates/reader-php/src/request/templates.rs)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

- [module `ikarita-reader-php::apps`](../apps.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/templates.rs:1`](../../../../../crates/reader-php/src/request/templates.rs#L1)
- [module `ikarita-reader-php::paths`](../paths.md) · approximate · `use` line · [`crates/reader-php/src/request/templates.rs:2`](../../../../../crates/reader-php/src/request/templates.rs#L2)

## Used by

- [module `ikarita-reader-php::request::lines`](lines.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/lines.rs:11`](../../../../../crates/reader-php/src/request/lines.rs#L11)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_php__apps["module apps"]:::outside
  crate__ikarita_reader_php__paths["module paths"]:::outside
  crate__ikarita_reader_php__request__lines["module lines"]
  crate__ikarita_reader_php__request__templates["module templates"]:::this
  crate__ikarita_reader_php__request__lines -.-> crate__ikarita_reader_php__request__templates
  crate__ikarita_reader_php__request__templates -.-> crate__ikarita_reader_php__apps
  crate__ikarita_reader_php__request__templates -.-> crate__ikarita_reader_php__paths
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
