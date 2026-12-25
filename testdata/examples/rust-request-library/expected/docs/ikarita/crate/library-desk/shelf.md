---
type: Part
title: "module library-desk::shelf"
description: "The books on the shelf."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::shelf`

# module `library-desk::shelf`

- Kind: module
- Code: [`src/shelf.rs`](../../../../src/shelf.rs)

## What it does

> The books on the shelf.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/shelf.rs:3`](../../../../src/shelf.rs#L3)

## Used by

- [module `library-desk::books`](books.md) · approximate · 1 relation of a part inside · [`src/books/pages.rs:10`](../../../../src/books/pages.rs#L10)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/state.rs:9`](../../../../src/state.rs#L9)

Indirect: 7 more parts, through the parts above.

## Addresses to check

- `/books`, `/books/search`, `/books/{id}`

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__books["module books"]
  crate__library_desk__shelf["module shelf"]:::this
  crate__library_desk__state["module state"]
  crate__library_desk__books -.-> crate__library_desk__shelf
  crate__library_desk__shelf --> data_store__database_postgresql
  crate__library_desk__state -.-> crate__library_desk__shelf
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
