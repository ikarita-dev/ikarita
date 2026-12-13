---
type: Part
title: "crate shared-a"
description: "The code that only Worker A uses."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shared-a`

# crate `shared-a`

- Kind: crate
- Output: library
- Code: [`crates/shared-a/src/lib.rs`](../../../crates/shared-a/src/lib.rs)
- Tags: `worker`

## What it does

> The code that only Worker A uses.

## Entry points and pages

None.

## Uses

- [D1 database `db-a`](../data-store/d1-db-a.md) · exact · binding `DB` · [`crates/shared-a/src/lib.rs:7`](../../../crates/shared-a/src/lib.rs#L7)

## Used by

- [crate `worker-a`](worker-a.md) · exact · Cargo dependency · [`workers/a/Cargo.toml:11`](../../../workers/a/Cargo.toml#L11)

## Neighbours

```mermaid
flowchart TB
  crate__shared_a("crate shared-a · library"):::this
  crate__worker_a("crate worker-a · Worker")
  data_store__d1_db_a[("D1 database db-a")]
  crate__shared_a --> data_store__d1_db_a
  crate__worker_a --> crate__shared_a
  classDef this stroke-width:3px
```
