---
type: Part
title: "module app::jobs"
description: "The jobs that the app runs each night."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `app`](../app.md) › module `app::jobs`

# module `app::jobs`

- Kind: module
- Code: [`crates/app/src/jobs.rs`](../../../../crates/app/src/jobs.rs)

## What it does

> The jobs that the app runs each night.

## Entry points and pages

None.

## Uses

- [crate `data`](../data.md) · approximate · 1 relation of a part inside · [`crates/app/src/jobs/sweep.rs:3`](../../../../crates/app/src/jobs/sweep.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__data("crate data · library"):::outside
  crate__app__jobs["module jobs"]:::this
  crate__app__jobs -.-> crate__data
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__data("crate data · library"):::outside
  subgraph crate__app__jobs ["module jobs"]
    crate__app__jobs__sweep["module sweep"]
  end
  crate__app__jobs__sweep -.-> crate__data
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `app::jobs::sweep`](jobs/sweep.md) · Removes the sessions that are too old. · uses 1, used by 0
