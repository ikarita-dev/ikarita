---
type: Part
title: "crate lonely"
description: "The code that no Worker uses."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `lonely`

# crate `lonely`

- Kind: crate
- Output: library
- Code: [`crates/lonely/src/lib.rs`](../../../crates/lonely/src/lib.rs)
- Tags: `worker`

## What it does

> The code that no Worker uses.

## Entry points and pages

None.

## Uses

- [D1 database `db-a`](../data-store/d1-db-a.md) · exact · binding `DB` · [`crates/lonely/src/lib.rs:7`](../../../crates/lonely/src/lib.rs#L7)
- [D1 database `db-b`](../data-store/d1-db-b.md) · exact · binding `DB` · [`crates/lonely/src/lib.rs:7`](../../../crates/lonely/src/lib.rs#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__lonely("crate lonely · library"):::this
  data_store__d1_db_a[("D1 database db-a")]
  data_store__d1_db_b[("D1 database db-b")]
  crate__lonely --> data_store__d1_db_a
  crate__lonely --> data_store__d1_db_b
  classDef this stroke-width:3px
```
