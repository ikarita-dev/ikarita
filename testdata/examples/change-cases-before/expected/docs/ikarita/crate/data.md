---
type: Part
title: "crate data"
description: "The data of the app: the cache of the sessions and the store of the rows."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `data`

# crate `data`

- Kind: crate
- Output: library
- Code: [`crates/data/src/lib.rs`](../../../crates/data/src/lib.rs)
- Tags: `worker`

## What it does

> The data of the app: the cache of the sessions and the store of the
> rows.

## Entry points and pages

None.

## Uses

- [KV namespace `SESSIONS`](../data-store/kv-+sessions.md) · exact · 1 relation of a part inside · [`crates/data/src/cache.rs:16`](../../../crates/data/src/cache.rs#L16)

## Used by

- [crate `app`](app.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/app/Cargo.toml:13`](../../../crates/app/Cargo.toml#L13)
- [crate `legacy`](legacy.md) · exact · Cargo dependency · [`crates/legacy/Cargo.toml:8`](../../../crates/legacy/Cargo.toml#L8)

## Neighbours

```mermaid
flowchart TB
  crate__app("crate app · Worker")
  crate__data("crate data · library"):::this
  crate__legacy("crate legacy · library")
  data_store__kv__Psessions[("KV namespace SESSIONS")]
  crate__app --> crate__data
  crate__data --> data_store__kv__Psessions
  crate__legacy --> crate__data
  classDef this stroke-width:3px
```

## Inside

This level has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  data_store__kv__Psessions[("KV namespace SESSIONS")]:::outside
  subgraph crate__data ["crate data · library"]
    crate__data__cache["module cache"]
    crate__data__store["module store"]
  end
  crate__data__cache --> data_store__kv__Psessions
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `data::cache`](data/cache.md) · Keeps the sessions of the users in the cache. · uses 1, used by 0
- [module `data::store`](data/store.md) · Stores the rows of the app. · uses 0, used by 0
