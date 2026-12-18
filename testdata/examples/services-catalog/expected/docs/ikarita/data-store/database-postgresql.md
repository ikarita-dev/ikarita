---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)

## Used for

`api ›`

- [module `api::db`](../crate/api/db.md): The orders in the database. Package `sqlx`.

## What it does

- Package: `sqlx ^0.8 (feature postgres) in crates/api/Cargo.toml`
- Variable that these files read: `DATABASE_URL`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `api`](../crate/api.md) · exact · package `sqlx`, and 1 relation of a part inside · [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · library")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  crate__api --> data_store__database_postgresql
  classDef this stroke-width:3px
```
