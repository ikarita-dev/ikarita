---
type: Part
title: "module ikarita-reader-php::routes::cake::template"
description: "Reads the keys in the path of a CakePHP route ({id}, or :id before CakePHP 5) and says which route answers a path first."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::template`

# module `ikarita-reader-php::routes::cake::template`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/template.rs`](../../../../../../crates/reader-php/src/routes/cake/template.rs)

## What it does

> Reads the keys in the path of a CakePHP route ({id}, or :id before CakePHP 5) and says which route answers a path first. The longest fixed start wins, then the order of the code.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4e6b92e.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/template.rs:3`](../../../../../../crates/reader-php/src/routes/cake/template.rs#L3)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/template.rs:6`](../../../../../../crates/reader-php/src/routes/cake/template.rs#L6)

## Used by

- [module `ikarita-reader-php::routes::cake::connect`](connect.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/connect.rs:6`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L6)
- [module `ikarita-reader-php::routes::cake::expand`](expand.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/expand.rs:6`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L6)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__cake__connect["module connect"]
  crate__ikarita_reader_php__routes__cake__expand["module expand"]
  crate__ikarita_reader_php__routes__cake__template["module template"]:::this
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__routes__cake__template
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_reader_php__routes__cake__template
  crate__ikarita_reader_php__routes__cake__template -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__cake__template -.-> crate__ikarita_reader_php__parse
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
