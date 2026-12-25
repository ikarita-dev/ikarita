---
type: Part
title: "module ikarita-reader-rust::request::sql"
description: "The tables of an SQL text (33d, \"The tables\"): the names that a statement reads and writes, and the tables that `CREATE TABLE` makes."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `ikarita-reader-rust`](../../ikarita-reader-rust.md) › [module `ikarita-reader-rust::request`](../request.md) › module `ikarita-reader-rust::request::sql`

# module `ikarita-reader-rust::request::sql`

- Kind: module
- Code: [`crates/reader-rust/src/request/sql.rs`](../../../../../crates/reader-rust/src/request/sql.rs)

## What it does

> The tables of an SQL text (33d, "The tables"): the names that a
> statement reads and writes, and the tables that `CREATE TABLE` makes.

## Entry points and pages

None.

## Uses

- [crate `ikarita-model`](../../ikarita-model.md) · approximate · `use` line, path in the code, and 1 relation of a part inside · [`crates/reader-rust/src/request/sql.rs:6`](../../../../../crates/reader-rust/src/request/sql.rs#L6)

## Used by

- [module `ikarita-reader-rust::request::follow`](follow.md) · approximate · 2 relations of parts inside · [`crates/reader-rust/src/request/follow/values.rs:14`](../../../../../crates/reader-rust/src/request/follow/values.rs#L14)

Indirect: 2 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  crate__ikarita_reader_rust__request__follow["module follow"]
  crate__ikarita_reader_rust__request__sql["module sql"]:::this
  crate__ikarita_reader_rust__request__follow -.-> crate__ikarita_reader_rust__request__sql
  crate__ikarita_reader_rust__request__sql -.-> crate__ikarita_model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__ikarita_model("crate ikarita-model · library"):::outside
  subgraph crate__ikarita_reader_rust__request__sql ["module sql"]
    crate__ikarita_reader_rust__request__sql__words["module words"]
  end
  crate__ikarita_reader_rust__request__sql__words -.-> crate__ikarita_model
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ikarita-reader-rust::request::sql::words`](sql/words.md) · The words of an SQL text: the names with no quotes and no schema, and the signs. · uses 1, used by 0
