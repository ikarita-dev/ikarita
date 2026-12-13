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

None at this level.

## Used by

- [crate `app`](app.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/app/Cargo.toml:13`](../../../crates/app/Cargo.toml#L13)

## Neighbours

```mermaid
flowchart TB
  crate__app("crate app · Worker")
  crate__data("crate data · library"):::this
  crate__app --> crate__data
  classDef this stroke-width:3px
```

## Inside

This level has 2 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph crate__data ["crate data · library"]
    crate__data__cache["module cache"]
    crate__data__store["module store"]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `data::cache`](data/cache.md) · Keeps the sessions of the users in the cache. · uses 0, used by 0
- [module `data::store`](data/store.md) · Stores the rows of the app. · uses 0, used by 0
