---
type: Part
title: "crate app-worker"
description: "The Worker of the app."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `app-worker`

# crate `app-worker`

- Kind: crate
- Output: Worker
- Code: [`crates/app-worker/src/lib.rs`](../../../crates/app-worker/src/lib.rs)
- Tags: `worker`

## What it does

> The Worker of the app.

## Entry points and pages

- Worker `fetch` · [`crates/app-worker/src/lib.rs:8`](../../../crates/app-worker/src/lib.rs#L8)

## Uses

- [D1 database `app`](../data-store/d1-app.md) · exact · 1 relation of a part inside · [`crates/app-worker/src/items.rs:7`](../../../crates/app-worker/src/items.rs#L7)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  crate__app_worker("crate app-worker · Worker"):::this
  data_store__d1_app[("D1 database app")]
  crate__app_worker --> data_store__d1_app
  classDef this stroke-width:3px
```

## Inside

This part has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__d1_app[("D1 database app")]:::outside
  subgraph crate__app_worker ["crate app-worker · Worker"]
    crate__app_worker__items["module items"]
  end
  crate__app_worker__items --> data_store__d1_app
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `app-worker::items`](app-worker/items.md) · Reads the items from the database. · uses 1, used by 0
