---
type: Part
title: "crate worker-a"
description: "The Worker A."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `worker-a`

# crate `worker-a`

- Kind: crate
- Output: Worker
- Code: [`workers/a/src/lib.rs`](../../../workers/a/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker A.

## Entry points and pages

None.

## Uses

- [crate `shared-a`](shared-a.md) · exact · Cargo dependency · [`workers/a/Cargo.toml:11`](../../../workers/a/Cargo.toml#L11)
- [crate `shared-both`](shared-both.md) · exact · Cargo dependency · [`workers/a/Cargo.toml:12`](../../../workers/a/Cargo.toml#L12)
- [D1 database `db-a`](../data-store/d1-db-a.md) · exact · binding `DB` · [`workers/a/src/lib.rs:7`](../../../workers/a/src/lib.rs#L7)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shared_a("crate shared-a · library")
  crate__shared_both("crate shared-both · library")
  crate__worker_a("crate worker-a · Worker"):::this
  data_store__d1_db_a[("D1 database db-a")]
  crate__worker_a --> crate__shared_a
  crate__worker_a --> crate__shared_both
  crate__worker_a --> data_store__d1_db_a
  classDef this stroke-width:3px
```
