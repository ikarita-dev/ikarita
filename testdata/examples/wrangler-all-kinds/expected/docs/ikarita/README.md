---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- SQL tables
- UTCP entry points
- calls over the network
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- relations between a Worker and the queue that it consumes
  - [`wrangler.toml:23`](../../wrangler.toml#L23)
- services that the code reaches by an address
- tests, examples, benchmarks and build scripts
- the difference between a read and a write

## Descriptions

0 of 0 parts have no description in the code.

The description of a part is its doc comment in the code.

## The top of the repository

The top of the repository has 5 parts and 0 relations.

```mermaid
flowchart TB
  data_store__d1_kinds_db[("D1 database kinds-db")]
  data_store__durable_object__Pc_Pounter[("Durable Object Counter")]
  data_store__kv__Pcache[("KV namespace CACHE")]
  data_store__queue_kinds_jobs[("queue kinds-jobs")]
  data_store__r2_kinds_files[("R2 bucket kinds-files")]
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [D1 database `kinds-db`](data-store/d1-kinds-db.md) · D1 database: binding `DB`, database name `kinds-db`. · uses 0, used by 0
- [Durable Object `Counter`](data-store/durable-object-+c+ounter.md) · Durable Object: binding `COUNTER`, class name `Counter`. · uses 0, used by 0
- [KV namespace `CACHE`](data-store/kv-+cache.md) · KV namespace: binding `CACHE`. · uses 0, used by 0
- [queue `kinds-jobs`](data-store/queue-kinds-jobs.md) · Queue: binding `JOBS`, queue name `kinds-jobs`. · uses 0, used by 0
- [R2 bucket `kinds-files`](data-store/r2-kinds-files.md) · R2 bucket: binding `FILES`, bucket name `kinds-files`. · uses 0, used by 0
