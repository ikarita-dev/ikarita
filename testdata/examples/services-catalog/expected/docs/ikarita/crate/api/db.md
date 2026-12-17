---
type: Part
title: "module api::db"
description: "The orders in the database."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `api`](../api.md) › module `api::db`

# module `api::db`

- Kind: module
- Code: [`crates/api/src/db.rs`](../../../../crates/api/src/db.rs)

## What it does

> The orders in the database.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`crates/api/src/db.rs:6`](../../../../crates/api/src/db.rs#L6)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__api__db["module db"]:::this
  crate__api__db --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
