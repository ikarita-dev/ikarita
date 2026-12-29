---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`Cargo.toml:10`](../../../Cargo.toml#L10)

## Used for

`seed-library ›`

- [module `seed-library::loans`](../crate/seed-library/loans.md): Writes down who has which seeds. Package `sqlx`.
- [module `seed-library::seeds`](../crate/seed-library/seeds.md): Shows the seeds. Package `sqlx`.

## What it does

- Package: `sqlx ^0.8 (feature postgres) in Cargo.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `seed-library`](../crate/seed-library.md) · exact · package `sqlx`, and 2 relations of parts inside · [`Cargo.toml:10`](../../../Cargo.toml#L10)

## Neighbours

```mermaid
flowchart TB
  crate__seed_library("crate seed-library · binary")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  crate__seed_library --> data_store__database_postgresql
  classDef this stroke-width:3px
```
