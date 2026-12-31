---
type: Part
title: "module ikarita-reader-php::request::data::models"
description: "Finds the table of each model of a CakePHP or Laravel app, for the table names on the box of the models."
x-ikarita-format: "1"
---

[Map](../../../../README.md) › [crate `ikarita-reader-php`](../../../ikarita-reader-php.md) › [module `ikarita-reader-php::request`](../../request.md) › [module `ikarita-reader-php::request::data`](../data.md) › module `ikarita-reader-php::request::data::models`

# module `ikarita-reader-php::request::data::models`

- Kind: module
- Code: [`crates/reader-php/src/request/data/models.rs`](../../../../../../crates/reader-php/src/request/data/models.rs)

## What it does

The description file:

> Finds the table of each model of a CakePHP or Laravel app, for the table names on the box of the models. A base class counts only when the code writes or uses its table.

Written by claude-code/claude-opus-5-6 on 2026-12-25, for commit 6aaed9f. The code changed after this text.

The doc comment:

> The table of each model itself, for the names on the box of the models (33f).

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../../ikarita-model.md) · approximate · `use` line · [`crates/reader-php/src/request/data/models.rs:6`](../../../../../../crates/reader-php/src/request/data/models.rs#L6)
- [module `ikarita-reader-php::parse`](../../parse.md) · approximate · `use` line, path in the code · [`crates/reader-php/src/request/data/models.rs:10`](../../../../../../crates/reader-php/src/request/data/models.rs#L10)
- [module `ikarita-reader-php::request::data::names`](names.md) · approximate · `use` line · [`crates/reader-php/src/request/data/models.rs:8`](../../../../../../crates/reader-php/src/request/data/models.rs#L8)

Indirect: 1 more part, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_php__parse["module parse"]:::outside
  crate__ikarita_reader_php__request__data__models["module models"]:::this
  crate__ikarita_reader_php__request__data__names["module names"]
  crate__ikarita_reader_php__request__data__models -.-> crate__ikarita_model
  crate__ikarita_reader_php__request__data__models -.-> crate__ikarita_reader_php__parse
  crate__ikarita_reader_php__request__data__models -.-> crate__ikarita_reader_php__request__data__names
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
