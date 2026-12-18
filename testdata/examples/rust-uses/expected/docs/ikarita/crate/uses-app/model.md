---
type: Part
title: "module uses-app::model"
description: "The model of the app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-app`](../uses-app.md) › module `uses-app::model`

# module `uses-app::model`

- Kind: module
- Code: [`crates/uses-app/src/model.rs`](../../../../crates/uses-app/src/model.rs)

## What it does

> The model of the app.

## Entry points and pages

None.

## Uses

None.

## Used by

- [module `uses-app::api`](api.md) · approximate · `use` line · [`crates/uses-app/src/api.rs:5`](../../../../crates/uses-app/src/api.rs#L5)
- [module `uses-app::cli`](cli.md) · approximate · `use` line · [`crates/uses-app/src/cli.rs:3`](../../../../crates/uses-app/src/cli.rs#L3)
- [module `uses-app::jobs`](jobs.md) · approximate · `use` line · [`crates/uses-app/src/jobs.rs:10`](../../../../crates/uses-app/src/jobs.rs#L10)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  crate__uses_app__api["module api"]
  crate__uses_app__cli["module cli"]
  crate__uses_app__jobs["module jobs"]
  crate__uses_app__model["module model"]:::this
  crate__uses_app__api -.-> crate__uses_app__model
  crate__uses_app__cli -.-> crate__uses_app__model
  crate__uses_app__jobs -.-> crate__uses_app__model
  classDef this stroke-width:3px
```
