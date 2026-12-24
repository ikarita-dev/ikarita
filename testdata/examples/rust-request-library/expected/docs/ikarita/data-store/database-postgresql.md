---
type: Part
title: "PostgreSQL database PostgreSQL"
description: "PostgreSQL database."
x-ikarita-format: "1"
---

[Map](../README.md) › PostgreSQL database `PostgreSQL`

# PostgreSQL database `PostgreSQL`

- Kind: PostgreSQL database
- Code: [`crates/ledger/Cargo.toml:9`](../../../crates/ledger/Cargo.toml#L9)

## Used for

`ledger ›`

- [module `ledger::change`](../crate/ledger/change.md): One function for each change of a loan. Package `sqlx`.
- [module `ledger::late`](../crate/ledger/late.md): The loans that are late. Package `sqlx`.

`library-desk ›`

- [module `library-desk::admin`](../crate/library-desk/admin.md): The pages for the people who run the library. Package `sqlx`.
- [module `library-desk::error`](../crate/library-desk/error.md): The error of the desk. Package `sqlx`.
- [module `library-desk::notify`](../crate/library-desk/notify.md): Two ways to tell a member something. Package `sqlx`.
- [module `library-desk::report`](../crate/library-desk/report.md): The report of the day. Package `sqlx`.
- [module `library-desk::shelf`](../crate/library-desk/shelf.md): The books on the shelf. Package `sqlx`.
- [module `library-desk::state`](../crate/library-desk/state.md): What each handler gets. Package `sqlx`.

`library-desk › members ›`

- [module `library-desk::members::store`](../crate/library-desk/members/store.md): Where the members are. Package `sqlx`.

## What it does

- Package: `sqlx ^0.8 (feature postgres) in Cargo.toml`
- Package: `sqlx ^0.8 (feature postgres) in crates/ledger/Cargo.toml`

## Not known from the code

- Where the data is kept in production, and whether these parts use one place or several.
- What data it keeps, beyond what the descriptions of its users say.
- What the app does when it is not available.
- How important it is for the people who use the app.

## Uses

None.

## Used by

- [crate `ledger`](../crate/ledger.md) · exact · package `sqlx`, and 2 relations of parts inside · [`crates/ledger/Cargo.toml:9`](../../../crates/ledger/Cargo.toml#L9)
- [crate `library-desk`](../crate/library-desk.md) · exact · package `sqlx`, and 7 relations of parts inside · [`Cargo.toml:15`](../../../Cargo.toml#L15)

## Neighbours

```mermaid
flowchart TB
  crate__ledger("crate ledger · library")
  crate__library_desk("crate library-desk · binary")
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::this
  crate__ledger --> data_store__database_postgresql
  crate__library_desk --> data_store__database_postgresql
  classDef this stroke-width:3px
```
