---
type: Part
title: "module garden-api::sheds"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `garden-api`](../garden-api.md) › module `garden-api::sheds`

# module `garden-api::sheds`

- Kind: module
- Code: [`api/src/sheds.rs`](../../../../api/src/sheds.rs)

## What it does

No description yet.

## Entry points and pages

- REST `GET /sheds` · [`api/src/main.rs:17`](../../../../api/src/main.rs#L17)

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`api/src/sheds.rs:2`](../../../../api/src/sheds.rs#L2)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__garden_api__sheds["module sheds"]:::this
  crate__garden_api__sheds --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
