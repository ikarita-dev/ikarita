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
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- jobs whose code is not on the map
  - [`wrangler.toml:23`](../../wrangler.toml#L23)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

0 of 0 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 6 parts and 1 relation.

```mermaid
flowchart TB
  data_store__d1_kinds_db[("D1 database kinds-db")]
  data_store__durable_object__Pc_Pounter[("Durable Object Counter")]
  data_store__kv__Pcache[("KV namespace CACHE")]
  job__queue_consumer_all_kinds>"queue consumer all-kinds"]
  data_store__queue_kinds_jobs[("queue kinds-jobs")]
  data_store__r2_kinds_files[("R2 bucket kinds-files")]
  job__queue_consumer_all_kinds --> data_store__queue_kinds_jobs
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows. The jobs are in the first rows.

### Row 1

- [queue consumer `all-kinds`](job/queue-consumer-all-kinds.md) · Queue consumer. · uses 1, used by 0

### Row 2

- [D1 database `kinds-db`](data-store/d1-kinds-db.md) · D1 database: binding `DB`, database name `kinds-db`. · uses 0, used by 0
- [Durable Object `Counter`](data-store/durable-object-+c+ounter.md) · Durable Object: binding `COUNTER`, class name `Counter`. · uses 0, used by 0
- [KV namespace `CACHE`](data-store/kv-+cache.md) · KV namespace: binding `CACHE`. · uses 0, used by 0
- [queue `kinds-jobs`](data-store/queue-kinds-jobs.md) · Queue: binding `JOBS`, queue name `kinds-jobs`. · uses 0, used by 1
- [R2 bucket `kinds-files`](data-store/r2-kinds-files.md) · R2 bucket: binding `FILES`, bucket name `kinds-files`. · uses 0, used by 0
