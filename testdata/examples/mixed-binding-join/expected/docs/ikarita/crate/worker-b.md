---
type: Part
title: "crate worker-b"
description: "The Worker B."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `worker-b`

# crate `worker-b`

- Kind: crate
- Output: Worker
- Code: [`workers/b/src/lib.rs`](../../../workers/b/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker B.

## Entry points and pages

None.

## Uses

- [crate `shared-both`](shared-both.md) · exact · Cargo dependency · [`workers/b/Cargo.toml:11`](../../../workers/b/Cargo.toml#L11)
- [D1 database `db-b`](../data-store/d1-db-b.md) · exact · binding `DB` · [`workers/b/src/lib.rs:7`](../../../workers/b/src/lib.rs#L7)

Indirect: 1 more part, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__shared_both("crate shared-both · library")
  crate__worker_b("crate worker-b · Worker"):::this
  data_store__d1_db_b[("D1 database db-b")]
  crate__worker_b --> crate__shared_both
  crate__worker_b --> data_store__d1_db_b
  classDef this stroke-width:3px
```
