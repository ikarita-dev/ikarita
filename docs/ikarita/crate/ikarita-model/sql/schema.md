---
type: Part
title: "module ikarita-model::sql::schema"
description: "The tables that a repository makes: its `.sql` files, and the texts with `CREATE TABLE`."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-model`](../../ikarita-model.md) › [module `ikarita-model::sql`](../sql.md) › module `ikarita-model::sql::schema`

# module `ikarita-model::sql::schema`

- Kind: module
- Code: [`crates/model/src/sql/schema.rs`](../../../../../crates/model/src/sql/schema.rs)

## What it does

> The tables that a repository makes: its `.sql` files, and the texts with
> `CREATE TABLE`.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::repo_path`](../repo_path.md) · approximate · `use` line · [`crates/model/src/sql/schema.rs:11`](../../../../../crates/model/src/sql/schema.rs#L11)
- [module `ikarita-model::sql::columns`](columns.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:6`](../../../../../crates/model/src/sql/schema.rs#L6)
- [module `ikarita-model::sql::keys`](keys.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:7`](../../../../../crates/model/src/sql/schema.rs#L7)
- [module `ikarita-model::sql::made`](made.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:8`](../../../../../crates/model/src/sql/schema.rs#L8)
- [module `ikarita-model::sql::words`](words.md) · approximate · `use` line, path in the code · [`crates/model/src/sql/schema.rs:9`](../../../../../crates/model/src/sql/schema.rs#L9)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model__repo_Upath["module repo_path"]:::outside
  crate__ikarita_model__sql__columns["module columns"]
  crate__ikarita_model__sql__keys["module keys"]
  crate__ikarita_model__sql__made["module made"]
  crate__ikarita_model__sql__schema["module schema"]:::this
  crate__ikarita_model__sql__words["module words"]
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__made
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__words
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
