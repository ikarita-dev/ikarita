---
type: Part
title: "module library-desk::members::store"
description: "Where the members are."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `library-desk`](../../library-desk.md) › [module `library-desk::members`](../members.md) › module `library-desk::members::store`

# module `library-desk::members::store`

- Kind: module
- Code: [`src/members/store.rs`](../../../../../src/members/store.rs)

## What it does

> Where the members are.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/members/store.rs:3`](../../../../../src/members/store.rs#L3)

## Used by

None.

## Addresses to check

- `/books`, `/loans`, `/members`, `/members/{id}/remind`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__members__store["module store"]:::this
  crate__library_desk__members__store --> data_store__database_postgresql
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
