---
type: Part
title: "module uses-app::api"
description: "The API of the app."
x-ikarita-format: "1"
---

[Map](../../README.md) › [crate `uses-app`](../uses-app.md) › module `uses-app::api`

# module `uses-app::api`

- Kind: module
- Code: [`crates/uses-app/src/api.rs`](../../../../crates/uses-app/src/api.rs)

## What it does

> The API of the app.

## Entry points and pages

None.

## Uses

- [crate `uses-core`](../uses-core.md) · approximate · `use` line, path in the code, and 3 relations of parts inside · [`crates/uses-app/src/api.rs:9`](../../../../crates/uses-app/src/api.rs#L9)
- [crate `uses-store`](../uses-store.md) · approximate · `use` line · [`crates/uses-app/src/api.rs:7`](../../../../crates/uses-app/src/api.rs#L7)
- [crate `uses_util`](../uses_util.md) · approximate · `use` line, and 1 relation of a part inside · [`crates/uses-app/src/api.rs:8`](../../../../crates/uses-app/src/api.rs#L8)
- [module `uses-app::jobs`](jobs.md) · approximate · 1 relation of a part inside · [`crates/uses-app/src/api/handlers.rs:3`](../../../../crates/uses-app/src/api/handlers.rs#L3)
- [module `uses-app::model`](model.md) · approximate · `use` line · [`crates/uses-app/src/api.rs:5`](../../../../crates/uses-app/src/api.rs#L5)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  crate__uses_core("crate uses-core · library"):::outside
  crate__uses_store("crate uses-store · library"):::outside
  crate__uses_Uutil("crate uses_util · library"):::outside
  crate__uses_app__api["module api"]:::this
  crate__uses_app__jobs["module jobs"]
  crate__uses_app__model["module model"]
  crate__uses_app__api -.-> crate__uses_core
  crate__uses_app__api -.-> crate__uses_store
  crate__uses_app__api -.-> crate__uses_Uutil
  crate__uses_app__api -.-> crate__uses_app__jobs
  crate__uses_app__api -.-> crate__uses_app__model
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```

## Inside

This level has 1 part inside, 1 related part outside and 1 relation.

```mermaid
flowchart TB
  crate__uses_app__jobs["module jobs"]:::outside
  subgraph crate__uses_app__api ["module api"]
    crate__uses_app__api__handlers["module handlers"]
  end
  crate__uses_app__api__handlers -.-> crate__uses_app__jobs
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [module `uses-app::api::handlers`](api/handlers.md) · The handlers of the API. · uses 1, used by 0
