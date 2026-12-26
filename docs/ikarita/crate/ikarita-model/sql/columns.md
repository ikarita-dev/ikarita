---
type: Part
title: "module ikarita-model::sql::columns"
description: "The columns that a table has now (36b): the ones of `CREATE TABLE`, and then each `ALTER TABLE` in the order of the migrations."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::columns`

# module `ikarita-model::sql::columns`

- Kind: module
- Code: [`crates/model/src/sql/columns.rs`](../../../../../crates/model/src/sql/columns.rs)

## What it does

> The columns that a table has now (36b): the ones of `CREATE TABLE`, and
> then each `ALTER TABLE` in the order of the migrations. A statement that
> this code cannot read makes the list open: it can be incomplete.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::sql::words`](words.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/columns.rs:7`](../../../../../crates/model/src/sql/columns.rs#L7)

## Used by

- [module `ikarita-model::sql::in_text`](in_text.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/in_text.rs:4`](../../../../../crates/model/src/sql/in_text.rs#L4)
- [module `ikarita-model::sql::keys`](keys.md) · approximate · `use` line · [`crates/model/src/sql/keys.rs:5`](../../../../../crates/model/src/sql/keys.rs#L5)
- [module `ikarita-model::sql::relations`](relations.md) · approximate · `use` line · [`crates/model/src/sql/relations.rs:7`](../../../../../crates/model/src/sql/relations.rs#L7)
- [module `ikarita-model::sql::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:6`](../../../../../crates/model/src/sql/schema.rs#L6)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__columns["module columns"]:::this
  crate__ikarita_model__sql__in_Utext["module in_text"]
  crate__ikarita_model__sql__keys["module keys"]
  crate__ikarita_model__sql__relations["module relations"]
  crate__ikarita_model__sql__schema["module schema"]
  crate__ikarita_model__sql__words["module words"]
  crate__ikarita_model__sql__columns -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__keys -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__columns
  classDef this stroke-width:3px
```
