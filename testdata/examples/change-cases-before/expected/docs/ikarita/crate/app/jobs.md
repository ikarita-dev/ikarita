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

- [crate `data`](../data.md) · approximate · `use` line · [`crates/app/src/jobs.rs:3`](../../../../crates/app/src/jobs.rs#L3)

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
