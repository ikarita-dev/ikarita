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

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__api("crate api · library"):::this
  crate__shared("crate shared · library")
  crate__api --> crate__shared
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__api ["crate api · library"]
    crate__api__billing["module billing"]
    crate__api__db["module db"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `api::billing`](api/billing.md) · The bills of the orders. · uses 0, used by 0
- [module `api::db`](api/db.md) · The orders in the database. · uses 0, used by 0
