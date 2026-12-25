---
type: Part
title: "module ikarita-model::sql::in_text"
description: "SQL that is a text in SQL: `EXECUTE 'ALTER TABLE …'` (36b)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::in_text`

# module `ikarita-model::sql::in_text`

- Kind: module
- Code: [`crates/model/src/sql/in_text.rs`](../../../../../crates/model/src/sql/in_text.rs)

## What it does

> SQL that is a text in SQL: `EXECUTE 'ALTER TABLE …'` (36b). It runs only
> when its code says so, and a part of it can be a value.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::sql::columns`](columns.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/in_text.rs:4`](../../../../../crates/model/src/sql/in_text.rs#L4)
- [module `ikarita-model::sql::words`](words.md) · approximate · `use` line · [`crates/model/src/sql/in_text.rs:5`](../../../../../crates/model/src/sql/in_text.rs#L5)

## Used by

- [module `ikarita-model::sql::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:7`](../../../../../crates/model/src/sql/schema.rs#L7)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__columns["module columns"]
  crate__ikarita_model__sql__in_Utext["module in_text"]:::this
  crate__ikarita_model__sql__schema["module schema"]
  crate__ikarita_model__sql__words["module words"]
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__in_Utext
  classDef this stroke-width:3px
```
