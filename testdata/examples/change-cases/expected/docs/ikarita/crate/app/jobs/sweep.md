---
type: Part
title: "module app::jobs::sweep"
description: "Removes the sessions that are too old."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `app`](../../app.md) › [module `app::jobs`](../jobs.md) › module `app::jobs::sweep`

# module `app::jobs::sweep`

- Kind: module
- Code: [`crates/app/src/jobs/sweep.rs`](../../../../../crates/app/src/jobs/sweep.rs)

## What it does

> Removes the sessions that are too old.

## Entry points and pages

None.

## Uses

- [crate `data`](../../data.md) · approximate · `use` line, path in the code · [`crates/app/src/jobs/sweep.rs:3`](../../../../../crates/app/src/jobs/sweep.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__data("crate data · library"):::outside
  crate__app__jobs__sweep["module sweep"]:::this
  crate__app__jobs__sweep -.-> crate__data
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
