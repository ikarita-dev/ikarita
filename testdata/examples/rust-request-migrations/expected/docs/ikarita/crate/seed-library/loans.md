---
type: Part
title: "module seed-library::loans"
description: "Writes down who has which seeds."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `seed-library`](../seed-library.md) › module `seed-library::loans`

# module `seed-library::loans`

- Kind: module
- Code: [`src/loans.rs`](../../../../src/loans.rs)

## What it does

> Writes down who has which seeds.

## Entry points and pages

- REST `DELETE /loans` · [`src/main.rs:12`](../../../../src/main.rs#L12)
- REST `POST /loans` · [`src/main.rs:12`](../../../../src/main.rs#L12)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/loans.rs:4`](../../../../src/loans.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__seed_library__loans["module loans"]:::this
  crate__seed_library__loans --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
