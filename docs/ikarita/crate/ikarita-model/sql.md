---
type: Part
title: "module ikarita-model::sql"
description: "The tables of an SQL text (33d, \"The tables\"): the names that a statement reads and writes, and the tables that `CREATE TABLE` makes."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ikarita-model`](../ikarita-model.md) › module `ikarita-model::sql`

# module `ikarita-model::sql`

- Kind: module
- Code: [`crates/model/src/sql.rs`](../../../../crates/model/src/sql.rs)

## What it does

> The tables of an SQL text (33d, "The tables"): the names that a
> statement reads and writes, and the tables that `CREATE TABLE` makes.
> The readers of each language that writes SQL as text use it.

## Entry points and pages

None.

## Uses

- [module `ikarita-model::repo_path`](repo_path.md) · approximate · 2 relations of parts inside · [`crates/model/src/sql/missing.rs:9`](../../../../crates/model/src/sql/missing.rs#L9)

## Used by

- [crate `ikarita-reader-go`](../ikarita-reader-go.md) · approximate · 3 relations of parts inside · [`crates/reader-go/src/request/outline/expr.rs:38`](../../../../crates/reader-go/src/request/outline/expr.rs#L38)
- [crate `ikarita-reader-php`](../ikarita-reader-php.md) · approximate · 1 relation of a part inside · [`crates/reader-php/src/request/schema.rs:8`](../../../../crates/reader-php/src/request/schema.rs#L8)
- [crate `ikarita-reader-python`](../ikarita-reader-python.md) · approximate · 4 relations of parts inside · [`crates/reader-python/src/request.rs:9`](../../../../crates/reader-python/src/request.rs#L9)
- [crate `ikarita-reader-rust`](../ikarita-reader-rust.md) · approximate · 6 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:15`](../../../../crates/reader-rust/src/request/follow/values.rs#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_reader_go("crate ikarita-reader-go · library"):::outside
  crate__ikarita_reader_php("crate ikarita-reader-php · library"):::outside
  crate__ikarita_reader_python("crate ikarita-reader-python · library"):::outside
  crate__ikarita_reader_rust("crate ikarita-reader-rust · library"):::outside
  crate__ikarita_model__repo_Upath["module repo_path"]
  crate__ikarita_model__sql["module sql"]:::this
  crate__ikarita_reader_go -.-> crate__ikarita_model__sql
  crate__ikarita_reader_php -.-> crate__ikarita_model__sql
  crate__ikarita_reader_python -.-> crate__ikarita_model__sql
  crate__ikarita_reader_rust -.-> crate__ikarita_model__sql
  crate__ikarita_model__sql -.-> crate__ikarita_model__repo_Upath
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 8 parts inside, 1 related part outside and 17 relations.

```mermaid
flowchart TB
  crate__ikarita_model__repo_Upath["module repo_path"]:::outside
  subgraph crate__ikarita_model__sql ["module sql"]
    crate__ikarita_model__sql__columns["module columns"]
    crate__ikarita_model__sql__in_Utext["module in_text"]
    crate__ikarita_model__sql__keys["module keys"]
    crate__ikarita_model__sql__made["module made"]
    crate__ikarita_model__sql__missing["module missing"]
    crate__ikarita_model__sql__relations["module relations"]
    crate__ikarita_model__sql__schema["module schema"]
    crate__ikarita_model__sql__words["module words"]
  end
  crate__ikarita_model__sql__columns -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__in_Utext -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__keys -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__keys -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__made -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__missing -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_model__sql__missing -.-> crate__ikarita_model__sql__words
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__in_Utext
  crate__ikarita_model__sql__relations -.-> crate__ikarita_model__sql__made
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__repo_Upath
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__columns
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__keys
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__made
  crate__ikarita_model__sql__schema -.-> crate__ikarita_model__sql__words
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-model::sql::missing`](sql/missing.md) · Names the tables that a query uses and that nothing in the repository makes. · uses 2, used by 0
- [module `ikarita-model::sql::relations`](sql/relations.md) · The tables that point to another one (36c): what each statement of the migrations does to the foreign keys, and the lists of now. · uses 3, used by 0
- [module `ikarita-model::sql::schema`](sql/schema.md) · The tables that a repository makes: its `.sql` files, and the texts with `CREATE TABLE`. · uses 5, used by 0

### Row 2

- [module `ikarita-model::sql::in_text`](sql/in_text.md) · SQL that is a text in SQL: `EXECUTE 'ALTER TABLE …'` (36b). · uses 3, used by 1
- [module `ikarita-model::sql::keys`](sql/keys.md) · The foreign keys that a table has now (36c), after each statement of the migrations. · uses 2, used by 3
- [module `ikarita-model::sql::made`](sql/made.md) · Where a statement makes a table and what its author wrote about it (36b). · uses 1, used by 2

### Row 3

- [module `ikarita-model::sql::columns`](sql/columns.md) · The columns that a table has now (36b): the ones of `CREATE TABLE`, and then each `ALTER TABLE` in the order of the migrations. · uses 1, used by 4
- [module `ikarita-model::sql::words`](sql/words.md) · The words of an SQL text: the names with no quotes and no schema, and the signs. · uses 0, used by 5
