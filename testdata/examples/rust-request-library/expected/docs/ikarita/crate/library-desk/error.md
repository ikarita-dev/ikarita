---
type: Part
title: "module library-desk::error"
description: "The error of the desk."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::error`

# module `library-desk::error`

- Kind: module
- Code: [`src/error.rs`](../../../../src/error.rs)

## What it does

> The error of the desk.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/error.rs:7`](../../../../src/error.rs#L7)

## Used by

- [module `library-desk::admin`](admin.md) · approximate · `use` line · [`src/admin.rs:7`](../../../../src/admin.rs#L7)
- [module `library-desk::books`](books.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:8`](../../../../src/books/pages.rs#L8)
- [module `library-desk::loans`](loans.md) · approximate · `use` line · [`src/loans/mod.rs:8`](../../../../src/loans/mod.rs#L8)
- [module `library-desk::members`](members.md) · approximate · `use` line · [`src/members/mod.rs:10`](../../../../src/members/mod.rs#L10)
- [module `library-desk::session`](session.md) · approximate · `use` line · [`src/session.rs:6`](../../../../src/session.rs#L6)

Indirect: 4 more parts, through the parts above.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__admin["module admin"]
  crate__library_desk__books["module books"]
  crate__library_desk__error["module error"]:::this
  crate__library_desk__loans["module loans"]
  crate__library_desk__members["module members"]
  crate__library_desk__session["module session"]
  crate__library_desk__admin -.-> crate__library_desk__error
  crate__library_desk__books -.-> crate__library_desk__error
  crate__library_desk__error --> data_store__database_postgresql
  crate__library_desk__loans -.-> crate__library_desk__error
  crate__library_desk__members -.-> crate__library_desk__error
  crate__library_desk__session -.-> crate__library_desk__error
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
