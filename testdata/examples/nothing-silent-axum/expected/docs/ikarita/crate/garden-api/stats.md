---
type: Part
title: "module garden-api::stats"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `garden-api`](../garden-api.md) › module `garden-api::stats`

# module `garden-api::stats`

- Kind: module
- Code: [`api/src/stats.rs`](../../../../api/src/stats.rs)

## What it does

No description yet.

## Entry points and pages

- REST `GET /stats` · [`api/src/main.rs:16`](../../../../api/src/main.rs#L16)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`api/src/stats.rs:2`](../../../../api/src/stats.rs#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__garden_api__stats["module stats"]:::this
  crate__garden_api__stats --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
