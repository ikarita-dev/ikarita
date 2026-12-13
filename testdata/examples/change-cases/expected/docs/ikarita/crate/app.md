---
type: Part
title: "crate app"
description: "The Worker of the app."
x-ikarita-format: "1"
---

[Map](../README.md) › crate `app`

# crate `app`

- Kind: crate
- Output: Worker
- Code: [`crates/app/src/lib.rs`](../../../crates/app/src/lib.rs)
- Tags: `askama`, `axum`, `worker`

## What it does

> The Worker of the app. It answers the requests and runs the jobs.

## Entry points and pages

- REST `GET /health` · [`crates/app/src/lib.rs:12`](../../../crates/app/src/lib.rs#L12)
- Worker `fetch` · [`crates/app/src/lib.rs:21`](../../../crates/app/src/lib.rs#L21)
- Page `home.html` · [module `app::pages`](app/pages.md) · [`crates/app/src/pages.rs:10`](../../../crates/app/src/pages.rs#L10)

## Uses

- [crate `data`](data.md) · exact · Cargo dependency, and 1 relation of a part inside · [`crates/app/Cargo.toml:13`](../../../crates/app/Cargo.toml#L13)
- [D1 database `app-db`](../data-store/d1-app-db.md) · exact · binding `DB` · [`crates/app/src/lib.rs:23`](../../../crates/app/src/lib.rs#L23)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__app("crate app · Worker"):::this
  crate__data("crate data · library")
  data_store__d1_app_db[("D1 database app-db")]
  crate__app --> crate__data
  crate__app --> data_store__d1_app_db
  classDef this stroke-width:3px
```

## Inside

This level has 2 parts inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__data("crate data · library"):::outside
  subgraph crate__app ["crate app · Worker"]
    crate__app__jobs["module jobs"]
    crate__app__pages["module pages"]
  end
  crate__app__jobs -.-> crate__data
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `app::jobs`](app/jobs.md) · The jobs that the app runs each night. · uses 1, used by 0
- [module `app::pages`](app/pages.md) · The pages that the app shows. · uses 0, used by 0
