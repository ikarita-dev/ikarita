---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`api/Cargo.toml:10`](../../../api/Cargo.toml#L10)

## Used for

`garden-api ›`

- [module `garden-api::sheds`](../crate/garden-api/sheds.md): No description yet. Package `sqlx`.
- [module `garden-api::stats`](../crate/garden-api/stats.md): No description yet. Package `sqlx`.
- [module `garden-api::visits`](../crate/garden-api/visits.md): No description yet. Package `sqlx`.

## What it does

- Package: `sqlx ^0.8 (feature postgres) in api/Cargo.toml`
- Variable that these files read: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `garden-api`](../crate/garden-api.md) · exact · package `sqlx`, and 3 relations of parts inside · [`api/Cargo.toml:10`](../../../api/Cargo.toml#L10)

## Neighbours

```mermaid
flowchart TB
  crate__garden_api("crate garden-api · binary")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  crate__garden_api --> data_store__database_postgresql
  classDef this stroke-width:3px
```
