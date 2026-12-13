---
type: Part
title: "module uses-app::jobs"
description: "The jobs of the app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-app`](../uses-app.md) › module `uses-app::jobs`

# module `uses-app::jobs`

- Kind: module
- Code: [`crates/uses-app/src/jobs.rs`](../../../../crates/uses-app/src/jobs.rs)

## What it does

> The jobs of the app.

## Entry points and pages

None.

## Uses

- [crate `uses-core`](../uses-core.md) · approximate · path in the code, and 1 relation of a part inside · [`crates/uses-app/src/jobs.rs:4`](../../../../crates/uses-app/src/jobs.rs#L4)
- [crate `uses_util`](../uses_util.md) · approximate · 1 relation of a part inside · [`crates/uses-app/src/jobs.rs:24`](../../../../crates/uses-app/src/jobs.rs#L24)
- [module `uses-app::model`](model.md) · approximate · `use` line · [`crates/uses-app/src/jobs.rs:10`](../../../../crates/uses-app/src/jobs.rs#L10)

## Used by

- [module `uses-app::api`](api.md) · approximate · 1 relation of a part inside · [`crates/uses-app/src/api/handlers.rs:3`](../../../../crates/uses-app/src/api/handlers.rs#L3)

## Neighbours

```mermaid
flowchart TB
  crate__uses_core("crate uses-core · library"):::outside
  crate__uses_Uutil("crate uses_util · library"):::outside
  crate__uses_app__api["module api"]
  crate__uses_app__jobs["module jobs"]:::this
  crate__uses_app__model["module model"]
  crate__uses_app__api -.-> crate__uses_app__jobs
  crate__uses_app__jobs -.-> crate__uses_core
  crate__uses_app__jobs -.-> crate__uses_Uutil
  crate__uses_app__jobs -.-> crate__uses_app__model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
