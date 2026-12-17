---
type: Part
title: "crate both"
description: "A crate with sqlx and two database features."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `both`

# crate `both`

- Kind: crate
- Output: library
- Code: [`crates/both/src/lib.rs`](../../../crates/both/src/lib.rs)
- Tags: `sqlx`

## What it does

The `description` in `Cargo.toml`: A crate with sqlx and two database features.

The doc comment:

> A crate with sqlx and two database features.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlx` · [`crates/both/Cargo.toml:8`](../../../crates/both/Cargo.toml#L8)
- [SQLite database `SQLite`](../data-store/database-sqlite.md) · exact · package `sqlx` · [`crates/both/Cargo.toml:8`](../../../crates/both/Cargo.toml#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__both("crate both · library"):::this
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  data_store__database_sqlite[("SQLite database SQLite")]
  crate__both --> data_store__database_postgresql
  crate__both --> data_store__database_sqlite
  classDef this stroke-width:3px
```
