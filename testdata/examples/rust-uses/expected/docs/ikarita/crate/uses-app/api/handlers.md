---
type: Part
title: "module uses-app::api::handlers"
description: "The handlers of the API."
x-ikarita-format: "1"
---

[Map](../../../README.md) › [crate `uses-app`](../../uses-app.md) › [module `uses-app::api`](../api.md) › module `uses-app::api::handlers`

# module `uses-app::api::handlers`

- Kind: module
- Code: [`crates/uses-app/src/api/handlers.rs`](../../../../../crates/uses-app/src/api/handlers.rs)

## What it does

> The handlers of the API.

## Entry points and pages

None.

## Uses

- [module `uses-app::jobs`](../jobs.md) · approximate · `use` line, path in the code · [`crates/uses-app/src/api/handlers.rs:3`](../../../../../crates/uses-app/src/api/handlers.rs#L3)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__uses_app__api__handlers["module handlers"]:::this
  crate__uses_app__jobs["module jobs"]:::outside
  crate__uses_app__api__handlers -.-> crate__uses_app__jobs
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
