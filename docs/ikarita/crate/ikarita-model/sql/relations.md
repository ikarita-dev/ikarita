---
type: Part
title: "module ikarita-model::sql::relations"
description: "The tables that point to another one (36c): what each statement of the migrations does to the foreign keys, and the lists of now."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::relations`

# module `ikarita-model::sql::relations`

- Kind: module
- Code: [`crates/model/src/sql/relations.rs`](../../../../../crates/model/src/sql/relations.rs)

## What it does

> The tables that point to another one (36c): what each statement of the
> migrations does to the foreign keys, and the lists of now.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::sql::columns`](columns.md) · approximate · `use` line · [`crates/model/src/sql/relations.rs:7`](../../../../../crates/model/src/sql/relations.rs#L7)
- [module `ikarita-model::sql::in_text`](in_text.md) · approximate · `use` line · [`crates/model/src/sql/relations.rs:8`](../../../../../crates/model/src/sql/relations.rs#L8)
- [module `ikarita-model::sql::made`](made.md) · approximate · `use` line · [`crates/model/src/sql/relations.rs:9`](../../../../../crates/model/src/sql/relations.rs#L9)

Indirect: 2 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__columns["module columns"]
  crate__ikarita_model__sql__in_Utext["module in_text"]
  crate__ikarita_model__sql__made["module made"]
  crate__ikarita_model__sql__relations["module relations"]:::this
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__in_Utext
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__made
  classDef this stroke-width:3px
```
