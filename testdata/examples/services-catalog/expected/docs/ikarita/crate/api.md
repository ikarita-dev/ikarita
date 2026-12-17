---
type: Part
title: "crate api"
description: "The API of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `api`

# crate `api`

- Kind: crate
- Output: library
- Code: [`crates/api/src/lib.rs`](../../../crates/api/src/lib.rs)
- Tags: `sqlx`

## What it does

The `description` in `Cargo.toml`: The API of the shop.

The doc comment:

> The API of the shop.

## Entry points and pages

None.

## Uses

- [crate `shared`](shared.md) · exact · Cargo dependency, `use` line · [`crates/api/Cargo.toml:9`](../../../crates/api/Cargo.toml#L9)
- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlx`, and 1 relation of a part inside · [`crates/api/Cargo.toml:10`](../../../crates/api/Cargo.toml#L10)
- [payment service `Stripe`](../outside-service/service-stripe.md) · exact · package `async-stripe`, and 1 relation of a part inside · [`crates/api/Cargo.toml:8`](../../../crates/api/Cargo.toml#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · library"):::this
  crate__shared("crate shared · library")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  outside_service__service_stripe[/"payment service Stripe"/]
  crate__api --> crate__shared
  crate__api --> data_store__database_postgresql
  crate__api --> outside_service__service_stripe
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 2 relations.

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  outside_service__service_stripe[/"payment service Stripe"/]:::outside
  subgraph crate__api ["crate api · library"]
    crate__api__billing["module billing"]
    crate__api__db["module db"]
  end
  crate__api__billing --> outside_service__service_stripe
  crate__api__db --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `api::billing`](api/billing.md) · The bills of the orders. · uses 1, used by 0
- [module `api::db`](api/db.md) · The orders in the database. · uses 1, used by 0
