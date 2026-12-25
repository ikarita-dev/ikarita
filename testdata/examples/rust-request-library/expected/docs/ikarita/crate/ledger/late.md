---
type: Part
title: "module ledger::late"
description: "The loans that are late."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `ledger`](../ledger.md) › module `ledger::late`

# module `ledger::late`

- Kind: module
- Code: [`crates/ledger/src/late.rs`](../../../../crates/ledger/src/late.rs)

## What it does

> The loans that are late.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`crates/ledger/src/late.rs:3`](../../../../crates/ledger/src/late.rs#L3)

## Used by

- [crate `library-desk`](../library-desk.md) · approximate · 1 relation of a part inside · [`src/admin.rs:30`](../../../../src/admin.rs#L30)

## Addresses to check

- `/admin/late`

## Neighbours

```mermaid
flowchart TB
  crate__library_desk("crate library-desk · binary"):::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__ledger__late["module late"]:::this
  crate__library_desk -.-> crate__ledger__late
  crate__ledger__late --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
