---
type: Part
title: "module ikarita-reader-php::routes::cake::connect"
description: "Keeps each route that a CakePHP route file connects, with its path, its target, its options and its place in the code."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::connect`

# module `ikarita-reader-php::routes::cake::connect`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/connect.rs`](../../../../../../crates/reader-php/src/routes/cake/connect.rs)

## What it does

> Keeps each route that a CakePHP route file connects, with its path, its target, its options and its place in the code. The routes of the map come from this list only after all files are read, because a later route can answer before an earlier one.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4e6b92e. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/connect.rs:1`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L1)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/connect.rs:7`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L7)
- [module `ikarita-reader-php::routes::cake::limits`](limits.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/connect.rs:4`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L4)
- [module `ikarita-reader-php::routes::cake::scope`](scope.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/connect.rs:5`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L5)
- [module `ikarita-reader-php::routes::cake::template`](template.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/connect.rs:6`](../../../../../../crates/reader-php/src/routes/cake/connect.rs#L6)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__routes__cake__connect["module connect"]:::this
  crate__ikarita_reader_php__routes__cake__limits["module limits"]
  crate__ikarita_reader_php__routes__cake__scope["module scope"]
  crate__ikarita_reader_php__routes__cake__template["module template"]
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__routes__cake__limits
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__routes__cake__scope
  crate__ikarita_reader_php__routes__cake__connect -.-> crate__ikarita_reader_php__routes__cake__template
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
