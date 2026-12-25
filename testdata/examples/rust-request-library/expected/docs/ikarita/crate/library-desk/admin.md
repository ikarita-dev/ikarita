---
type: Part
title: "module library-desk::admin"
description: "The pages for the people who run the library."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::admin`

# module `library-desk::admin`

- Kind: module
- Code: [`src/admin.rs`](../../../../src/admin.rs)

## What it does

> The pages for the people who run the library.

## Entry points and pages

- REST `GET /admin/export/{table}` · [`src/admin.rs:16`](../../../../src/admin.rs#L16)
- REST `GET /admin/late` · [`src/admin.rs:26`](../../../../src/admin.rs#L26)
- REST `GET /admin/visits` · [`src/admin.rs:15`](../../../../src/admin.rs#L15)

## Uses

- [crate `ledger`](../ledger.md) · approximate · 1 relation of a part inside · [`src/admin.rs:30`](../../../../src/admin.rs#L30)
- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/admin.rs:35`](../../../../src/admin.rs#L35)
- [module `library-desk::error`](error.md) · approximate · `use` line · [`src/admin.rs:7`](../../../../src/admin.rs#L7)
- [module `library-desk::session`](session.md) · approximate · `use` line · [`src/admin.rs:8`](../../../../src/admin.rs#L8)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/admin.rs:9`](../../../../src/admin.rs#L9)

Indirect: 4 more parts, through the parts above.

## Used by

- [module `library-desk::routes`](routes.md) · approximate · `use` line, path in the code · [`src/routes.rs:10`](../../../../src/routes.rs#L10)

## Neighbours

```mermaid
flowchart TB
  crate__ledger("crate ledger · library"):::outside
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__admin["module admin"]:::this
  crate__library_desk__error["module error"]
  crate__library_desk__routes["module routes"]
  crate__library_desk__session["module session"]
  crate__library_desk__state["module state"]
  crate__library_desk__admin -.-> crate__ledger
  crate__library_desk__admin --> data_store__database_postgresql
  crate__library_desk__admin -.-> crate__library_desk__error
  crate__library_desk__admin -.-> crate__library_desk__session
  crate__library_desk__admin -.-> crate__library_desk__state
  crate__library_desk__routes -.-> crate__library_desk__admin
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
