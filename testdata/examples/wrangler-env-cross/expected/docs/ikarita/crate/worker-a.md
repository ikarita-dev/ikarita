---
type: Part
title: "crate worker-a"
description: "The Worker A: it writes the events of each request into its database."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `worker-a`

# crate `worker-a`

- Kind: crate
- Output: Worker
- Code: [`workers/a/src/lib.rs`](../../../workers/a/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker A: it writes the events of each request into its database.

## Entry points and pages

- Worker `fetch` · [`workers/a/src/lib.rs:5`](../../../workers/a/src/lib.rs#L5)

## Uses

- [D1 database `db-a`](../data-store/d1-db-a.md) · exact · binding `DB` · [`workers/a/src/lib.rs:7`](../../../workers/a/src/lib.rs#L7)
- [D1 database `db-b`](../data-store/d1-db-b.md) · exact · binding `DB` · [`workers/a/src/lib.rs:7`](../../../workers/a/src/lib.rs#L7)
- [queue `events`](../data-store/queue-events.md) · exact · binding `EVENTS` · [`workers/a/src/lib.rs:9`](../../../workers/a/src/lib.rs#L9)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__worker_a("crate worker-a · Worker"):::this
  data_store__d1_db_a[("D1 database db-a")]
  data_store__d1_db_b[("D1 database db-b")]
  data_store__queue_events[("queue events")]
  crate__worker_a --> data_store__d1_db_a
  crate__worker_a --> data_store__d1_db_b
  crate__worker_a --> data_store__queue_events
  classDef this stroke-width:3px
```
