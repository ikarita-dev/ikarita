---
type: Part
title: "module library-desk::notify"
description: "Two ways to tell a member something."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::notify`

# module `library-desk::notify`

- Kind: module
- Code: [`src/notify.rs`](../../../../src/notify.rs)

## What it does

> Two ways to tell a member something.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/notify.rs:3`](../../../../src/notify.rs#L3)
- [module `library-desk::members`](members.md) · approximate · `use` line · [`src/notify.rs:5`](../../../../src/notify.rs#L5)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/state.rs:8`](../../../../src/state.rs#L8)

Indirect: 7 more parts, through the parts above.

## Addresses to check

- approximate: `/members/{id}/remind`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__members["module members"]
  crate__library_desk__notify["module notify"]:::this
  crate__library_desk__state["module state"]
  crate__library_desk__notify --> data_store__database_postgresql
  crate__library_desk__notify -.-> crate__library_desk__members
  crate__library_desk__state -.-> crate__library_desk__notify
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
