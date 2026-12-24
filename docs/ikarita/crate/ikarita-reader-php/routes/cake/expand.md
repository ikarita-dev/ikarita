---
type: Part
title: "module ikarita-reader-php::routes::cake::expand"
description: "Turns the connected routes of a CakePHP app into the routes of the map: one for each controller and each action that a key such as :controller can name."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::routes`](../../routes.md) › [module `ikarita-reader-php::routes::cake`](../cake.md) › module `ikarita-reader-php::routes::cake::expand`

# module `ikarita-reader-php::routes::cake::expand`

- Kind: module
- Code: [`crates/reader-php/src/routes/cake/expand.rs`](../../../../../../crates/reader-php/src/routes/cake/expand.rs)

## What it does

> Turns the connected routes of a CakePHP app into the routes of the map: one for each controller and each action that a key such as :controller can name. It leaves out a route that another one always answers first, and names each controller that no route reaches.

Written by claude-code/claude-opus-5-6 on 2026-12-24, for commit 4e6b92e. The code changed after this text.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/expand.rs:3`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L3)
- [module `ikarita-reader-php::cake`](../../cake.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/expand.rs:8`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L8)
- [module `ikarita-reader-php::entries`](../../entries.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/expand.rs:9`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L9)
- [module `ikarita-reader-php::routes::cake::controllers`](controllers.md) · approximate · `use` line · [`crates/reader-php/src/routes/cake/expand.rs:5`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L5)
- [module `ikarita-reader-php::routes::cake::template`](template.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/routes/cake/expand.rs:6`](../../../../../../crates/reader-php/src/routes/cake/expand.rs#L6)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__cake["module cake"]:::outside
  crate__ikarita_reader_php__entries["module entries"]:::outside
  crate__ikarita_reader_php__routes__cake__controllers["module controllers"]
  crate__ikarita_reader_php__routes__cake__expand["module expand"]:::this
  crate__ikarita_reader_php__routes__cake__template["module template"]
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_model
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_reader_php__cake
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_reader_php__entries
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_reader_php__routes__cake__controllers
  crate__ikarita_reader_php__routes__cake__expand -.-> crate__ikarita_reader_php__routes__cake__template
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
