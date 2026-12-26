---
type: Part
title: "module ikarita-model::sql::made"
description: "Where a statement makes a table and what its author wrote about it (36b)."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::made`

# module `ikarita-model::sql::made`

- Kind: module
- Code: [`crates/model/src/sql/made.rs`](../../../../../crates/model/src/sql/made.rs)

## What it does

> Where a statement makes a table and what its author wrote about it (36b).

## Entry points and pages

None.

## Uses

- [module `ikarita-model::sql::keys`](keys.md) · approximate · `use` line · [`crates/model/src/sql/made.rs:4`](../../../../../crates/model/src/sql/made.rs#L4)

Indirect: 2 more parts, through the parts above.

## Used by

- [module `ikarita-model::sql::relations`](relations.md) · approximate · `use` line · [`crates/model/src/sql/relations.rs:9`](../../../../../crates/model/src/sql/relations.rs#L9)
- [module `ikarita-model::sql::schema`](schema.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:8`](../../../../../crates/model/src/sql/schema.rs#L8)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__sql__keys["module keys"]
  crate__ikarita_model__sql__made["module made"]:::this
  crate__ikarita_model__sql__relations["module relations"]
  crate__ikarita_model__sql__schema["module schema"]
  crate__ikarita_model__sql__made -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__made
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__made
  classDef this stroke-width:3px
```
