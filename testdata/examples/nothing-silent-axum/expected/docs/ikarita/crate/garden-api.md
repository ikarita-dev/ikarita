---
type: Part
title: "crate garden-api"
description: "The beds of a shared garden."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `garden-api`

# crate `garden-api`

- Kind: crate
- Output: binary
- Code: [`api/src/main.rs`](../../../api/src/main.rs)
- Tags: `axum`, `sqlx`

## What it does

The `description` in `Cargo.toml`: The beds of a shared garden.

## Entry points and pages

- REST `GET /sheds` · [module `garden-api::sheds`](garden-api/sheds.md) · [`api/src/main.rs:17`](../../../api/src/main.rs#L17)
- REST `GET /stats` · [module `garden-api::stats`](garden-api/stats.md) · [`api/src/main.rs:16`](../../../api/src/main.rs#L16)
- REST `GET /visits` · [module `garden-api::visits`](garden-api/visits.md) · [`api/src/main.rs:14`](../../../api/src/main.rs#L14)
- REST `POST /visits/new` · [module `garden-api::visits`](garden-api/visits.md) · [`api/src/main.rs:15`](../../../api/src/main.rs#L15)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlx`, and 3 relations of parts inside · [`api/Cargo.toml:10`](../../../api/Cargo.toml#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__garden_api("crate garden-api · binary"):::this
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  crate__garden_api --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 3 parts inside, 1 related part outside and 3 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph crate__garden_api ["crate garden-api · binary"]
    crate__garden_api__sheds["module sheds"]
    crate__garden_api__stats["module stats"]
    crate__garden_api__visits["module visits"]
  end
  crate__garden_api__sheds --> data_store__database_postgresql
  crate__garden_api__stats --> data_store__database_postgresql
  crate__garden_api__visits --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `garden-api::sheds`](garden-api/sheds.md) · No description yet. · uses 1, used by 0
- [module `garden-api::stats`](garden-api/stats.md) · No description yet. · uses 1, used by 0
- [module `garden-api::visits`](garden-api/visits.md) · No description yet. · uses 1, used by 0
