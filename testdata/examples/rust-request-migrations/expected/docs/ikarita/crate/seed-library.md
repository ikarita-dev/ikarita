---
type: Part
title: "crate seed-library"
description: "A library of seeds: a person takes some, and brings new ones back."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `seed-library`

# crate `seed-library`

- Kind: crate
- Output: binary
- Code: [`src/main.rs`](../../../src/main.rs)
- Tags: `axum`, `sqlx`

## What it does

The `description` in `Cargo.toml`: A library of seeds: a person takes some, and brings new ones back.

The doc comment:

> Starts the seed library.

## Entry points and pages

- REST `DELETE /loans` · [module `seed-library::loans`](seed-library/loans.md) · [`src/main.rs:12`](../../../src/main.rs#L12)
- REST `GET /seeds` · [module `seed-library::seeds`](seed-library/seeds.md) · [`src/main.rs:11`](../../../src/main.rs#L11)
- REST `POST /loans` · [module `seed-library::loans`](seed-library/loans.md) · [`src/main.rs:12`](../../../src/main.rs#L12)

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlx`, and 2 relations of parts inside · [`Cargo.toml:10`](../../../Cargo.toml#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__seed_library("crate seed-library · binary"):::this
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  crate__seed_library --> data_store__database_postgresql
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 1 related part outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph crate__seed_library ["crate seed-library · binary"]
    crate__seed_library__loans["module loans"]
    crate__seed_library__seeds["module seeds"]
  end
  crate__seed_library__loans --> data_store__database_postgresql
  crate__seed_library__seeds --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `seed-library::loans`](seed-library/loans.md) · Writes down who has which seeds. · uses 1, used by 0
- [module `seed-library::seeds`](seed-library/seeds.md) · Shows the seeds. · uses 1, used by 0
