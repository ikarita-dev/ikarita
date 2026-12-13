---
type: Part
title: "crate shared-both"
description: "The code that both Workers use."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `shared-both`

# crate `shared-both`

- Kind: crate
- Output: library
- Code: [`crates/shared-both/src/lib.rs`](../../../crates/shared-both/src/lib.rs)
- Tags: `worker`

## What it does

> The code that both Workers use.

## Entry points and pages

None.

## Uses

- [D1 database `db-a`](../data-store/d1-db-a.md) · exact · binding `DB` · [`crates/shared-both/src/lib.rs:7`](../../../crates/shared-both/src/lib.rs#L7)
- [D1 database `db-b`](../data-store/d1-db-b.md) · exact · binding `DB` · [`crates/shared-both/src/lib.rs:7`](../../../crates/shared-both/src/lib.rs#L7)

## Used by

- [crate `worker-a`](worker-a.md) · exact · Cargo dependency · [`workers/a/Cargo.toml:12`](../../../workers/a/Cargo.toml#L12)
- [crate `worker-b`](worker-b.md) · exact · Cargo dependency · [`workers/b/Cargo.toml:11`](../../../workers/b/Cargo.toml#L11)

## Neighbours

```mermaid
flowchart TB
  crate__shared_both("crate shared-both · library"):::this
  crate__worker_a("crate worker-a · Worker")
  crate__worker_b("crate worker-b · Worker")
  data_store__d1_db_a[("D1 database db-a")]
  data_store__d1_db_b[("D1 database db-b")]
  crate__shared_both --> data_store__d1_db_a
  crate__shared_both --> data_store__d1_db_b
  crate__worker_a --> crate__shared_both
  crate__worker_b --> crate__shared_both
  classDef this stroke-width:3px
```
