---
type: Part
title: "module library-desk::report"
description: "The report of the day."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `library-desk`](../library-desk.md) › module `library-desk::report`

# module `library-desk::report`

- Kind: module
- Code: [`src/report.rs`](../../../../src/report.rs)

## What it does

> The report of the day. No request reaches it.

## Entry points and pages

None.

## Uses

- [PostgreSQL database `PostgreSQL`](../../data-store/database-postgresql.md) · exact · package `sqlx` · [`src/report.rs:7`](../../../../src/report.rs#L7)
- [module `library-desk::clock`](clock.md) · approximate · `use` line · [`src/report.rs:3`](../../../../src/report.rs#L3)
- [module `library-desk::state`](state.md) · approximate · `use` line · [`src/report.rs:4`](../../../../src/report.rs#L4)

Indirect: 4 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__database_postgresql[("PostgreSQL database PostgreSQL")]:::outside
  crate__library_desk__clock["module clock"]
  crate__library_desk__report["module report"]:::this
  crate__library_desk__state["module state"]
  crate__library_desk__report --> data_store__database_postgresql
  crate__library_desk__report -.-> crate__library_desk__clock
  crate__library_desk__report -.-> crate__library_desk__state
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
