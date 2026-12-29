---
type: Part
title: "module seed-library::seeds"
description: "Shows the seeds."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `seed-library`](../seed-library.md) › module `seed-library::seeds`

# module `seed-library::seeds`

- Kind: module
- Code: [`src/seeds.rs`](../../../../src/seeds.rs)

## What it does

> Shows the seeds.

## Entry points and pages

- REST `GET /seeds` · [`src/main.rs:11`](../../../../src/main.rs#L11)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/seeds.rs:4`](../../../../src/seeds.rs#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__seed_library__seeds["module seeds"]:::this
  crate__seed_library__seeds --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
