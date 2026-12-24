---
type: Part
title: "crate ledger"
description: "The loans and the fines of the library."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `ledger`

# crate `ledger`

- Kind: crate
- Output: library
- Code: [`crates/ledger/src/lib.rs`](../../../crates/ledger/src/lib.rs)
- Tags: `sqlx`

## What it does

The `description` in `Cargo.toml`: The loans and the fines of the library.

The doc comment:

> The loans and the fines of the library.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../data-store/database-postgresql.md) · exact · package `sqlx`, and 2 relations of parts inside · [`crates/ledger/Cargo.toml:9`](../../../crates/ledger/Cargo.toml#L9)

## Used by

- [crate `library-desk`](library-desk.md) · exact · Cargo dependency, and 3 relations of parts inside · [`Cargo.toml:14`](../../../Cargo.toml#L14)

## Neighbours

```mermaid
flowchart TB
  crate__ledger("crate ledger · library"):::this
  crate__library_desk("crate library-desk · binary")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]
  crate__ledger --> data_store__database_postgresql
  crate__library_desk --> crate__ledger
  classDef this stroke-width:3px
```

## Inside

This part has 2 parts inside, 2 related parts outside and 4 relations.

```mermaid
flowchart TB
  crate__library_desk("crate library-desk · binary"):::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  subgraph crate__ledger ["crate ledger · library"]
    crate__ledger__change["module change"]
    crate__ledger__late["module late"]
  end
  crate__library_desk -.-> crate__ledger__change
  crate__library_desk -.-> crate__ledger__late
  crate__ledger__change --> data_store__database_postgresql
  crate__ledger__late --> data_store__database_postgresql
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `ledger::change`](ledger/change.md) · One function for each change of a loan. · uses 1, used by 1
- [module `ledger::late`](ledger/late.md) · The loans that are late. · uses 1, used by 1
