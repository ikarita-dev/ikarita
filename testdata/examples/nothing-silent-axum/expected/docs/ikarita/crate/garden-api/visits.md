---
type: Part
title: "module garden-api::visits"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `garden-api`](../garden-api.md) › module `garden-api::visits`

# module `garden-api::visits`

- Kind: module
- Code: [`api/src/visits.rs`](../../../../api/src/visits.rs)

## What it does

No description yet.

## Entry points and pages

- REST `GET /visits` · [`api/src/main.rs:14`](../../../../api/src/main.rs#L14)
- REST `POST /visits/new` · [`api/src/main.rs:15`](../../../../api/src/main.rs#L15)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`api/src/visits.rs:2`](../../../../api/src/visits.rs#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__garden_api__visits["module visits"]:::this
  crate__garden_api__visits --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
