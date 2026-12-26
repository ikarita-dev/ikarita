---
type: Part
title: "module ikarita-model::sql::keys"
description: "The foreign keys that a table has now (36c), after each statement of the migrations."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::keys`

# module `ikarita-model::sql::keys`

- Kind: module
- Code: [`crates/model/src/sql/keys.rs`](../../../../../crates/model/src/sql/keys.rs)

## What it does

> The foreign keys that a table has now (36c), after each statement of the
> migrations. A key that perhaps runs is not sure: the card does not show it
> and says that the list can be incomplete.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::sql::columns`](columns.md) · approximate · `use` line · [`crates/model/src/sql/keys.rs:5`](../../../../../crates/model/src/sql/keys.rs#L5)
- [module `ikarita-model::sql::words`](words.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/keys.rs:6`](../../../../../crates/model/src/sql/keys.rs#L6)

## Used by

- [module `ikarita-model::sql::in_text`](in_text.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/in_text.rs:5`](../../../../../crates/model/src/sql/in_text.rs#L5)
- [module `ikarita-model::sql::made`](made.md) · approximate · `use` line · [`crates/model/src/sql/made.rs:4`](../../../../../crates/model/src/sql/made.rs#L4)
- [module `ikarita-model::sql::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:7`](../../../../../crates/model/src/sql/schema.rs#L7)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__columns["module columns"]
  crate__ikarita_model__sql__in_Utext["module in_text"]
  crate__ikarita_model__sql__keys["module keys"]:::this
  crate__ikarita_model__sql__made["module made"]
  crate__ikarita_model__sql__schema["module schema"]
  crate__ikarita_model__sql__words["module words"]
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__keys -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__keys -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__made -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__keys
  classDef this stroke-width:3px
```
