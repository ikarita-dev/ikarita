---
type: Part
title: "module ledger::change"
description: "One function for each change of a loan."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ledger`](../ledger.md) › module `ledger::change`

# module `ledger::change`

- Kind: module
- Code: [`crates/ledger/src/change.rs`](../../../../crates/ledger/src/change.rs)

## What it does

> One function for each change of a loan.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`crates/ledger/src/change.rs:3`](../../../../crates/ledger/src/change.rs#L3)

## Used by

- [crate `library-desk`](../library-desk.md) · approximate · 1 relation of a part inside · [`src/loans/mod.rs:6`](../../../../src/loans/mod.rs#L6)

## Addresses to check

- `/loans`, `/loans/{id}`

## Neighbours

```mermaid
flowchart TB
  crate__library_desk("crate library-desk · binary"):::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__ledger__change["module change"]:::this
  crate__library_desk -.-> crate__ledger__change
  crate__ledger__change --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
